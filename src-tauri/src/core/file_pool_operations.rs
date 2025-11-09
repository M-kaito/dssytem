/**
 * 機能: ファイルプール操作の実装
 * 理由: 分割・置換・マージ・削除の具体的なロジック
 * 設計思想:
 *   - 各操作は純粋関数として実装
 *   - エラーハンドリングはResult型で統一
 *   - パフォーマンスを考慮した実装
 */
use regex::Regex;
use std::time::Instant;

use super::file_pool::*;
use crate::core::section_merger::{
    merge_loaded_sources, SectionExtractorConfig, SectionMergerOptions, SectionMergerSource,
};

/**
 * パイプライン実行コンテキスト
 * 機能: パイプライン実行中の状態を保持
 */
pub struct PipelineContext {
    /// ファイルプール
    pub file_pool: FilePool,
    /// ステップ実行結果の履歴
    pub step_results: Vec<StepResult>,
}

impl PipelineContext {
    /// 新しいコンテキストを作成
    pub fn new(initial_pool: Option<FilePool>) -> Self {
        Self {
            file_pool: initial_pool.unwrap_or_default(),
            step_results: Vec::new(),
        }
    }

    /**
     * ファイルを読み込んでプールに追加
     * 機能: 指定されたパスからファイルを読み込み
     */
    pub fn load_file(
        &mut self,
        path: String,
        file_id: String,
        _encoding: Option<String>,
    ) -> Result<Vec<String>, String> {
        // ファイル読み込み
        let content =
            std::fs::read_to_string(&path).map_err(|e| format!("ファイル読み込みエラー: {}", e))?;

        // ファイル名を抽出
        let name = std::path::Path::new(&path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown")
            .to_string();

        // ファイルプールに追加
        self.file_pool.add(FileEntry {
            id: file_id.clone(),
            name,
            content,
            source: FileSource::Loaded { path },
            created_at: chrono::Utc::now().to_rfc3339(),
        });

        Ok(vec![file_id])
    }

    /**
     * タグでファイルを分割
     * 機能: 開始タグと終了タグでファイルをセクションに分割
     *
     * @param step_index - ステップ番号
     * @param input_file - 入力ファイルID
     * @param start_tag - 開始タグ
     * @param end_tag - 終了タグ
     * @param output_mode - 出力モード
     * @returns 生成されたファイルID群
     */
    pub fn split_by_tag(
        &mut self,
        step_index: usize,
        input_file: &str,
        start_tag: &str,
        end_tag: &str,
        output_mode: &SplitOutputMode,
    ) -> Result<Vec<String>, String> {
        // 入力ファイル取得
        let input = self.file_pool.get(input_file)?;
        let content = input.content.clone();

        // セクション抽出
        let sections = extract_sections(&content, start_tag, end_tag)?;

        if sections.is_empty() {
            return Err(format!(
                "タグ '{}' ... '{}' で囲まれたセクションが見つかりません",
                start_tag, end_tag
            ));
        }

        // 出力ファイル生成
        let mut output_ids = Vec::new();

        match output_mode {
            SplitOutputMode::Auto { prefix } => {
                for (i, section) in sections.iter().enumerate() {
                    let file_id = format!("{}{}", prefix, i + 1);
                    let file_name = format!("{}{}.txt", prefix, i + 1);

                    self.file_pool.add(FileEntry {
                        id: file_id.clone(),
                        name: file_name,
                        content: section.clone(),
                        source: FileSource::Generated {
                            step_index,
                            operation: "split".to_string(),
                        },
                        created_at: chrono::Utc::now().to_rfc3339(),
                    });

                    output_ids.push(file_id);
                }
            }
        }

        Ok(output_ids)
    }

    /**
     * 検索置換
     * 機能: 文字列または正規表現で検索して置換
     *
     * @returns (出力ファイルID, 置換回数)
     */
    pub fn replace(
        &mut self,
        step_index: usize,
        input_file: &str,
        pattern: &str,
        replacement: &str,
        is_regex: bool,
        multiline: bool,
        output_mode: &ReplaceOutputMode,
    ) -> Result<(String, usize), String> {
        // 入力ファイル取得
        let input = self.file_pool.get(input_file)?;
        let content = input.content.clone();

        // 置換実行
        let (new_content, count) = if is_regex {
            // 正規表現モード
            let pattern_str = if multiline {
                format!("(?s){}", pattern)
            } else {
                pattern.to_string()
            };

            let re = Regex::new(&pattern_str).map_err(|e| format!("正規表現エラー: {}", e))?;

            let count = re.find_iter(&content).count();
            let result = re.replace_all(&content, replacement).to_string();

            (result, count)
        } else {
            // 通常の文字列置換
            let count = content.matches(pattern).count();
            (content.replace(pattern, replacement), count)
        };

        // 出力モードに応じて処理
        let output_id = match output_mode {
            ReplaceOutputMode::InPlace => {
                // その場更新
                self.file_pool.update_content(input_file, new_content)?;
                input_file.to_string()
            }
            ReplaceOutputMode::NewFile { file_id } => {
                // 新規ファイル作成
                self.file_pool.add(FileEntry {
                    id: file_id.clone(),
                    name: format!("{}.txt", file_id),
                    content: new_content,
                    source: FileSource::Generated {
                        step_index,
                        operation: "replace".to_string(),
                    },
                    created_at: chrono::Utc::now().to_rfc3339(),
                });
                file_id.clone()
            }
        };

        Ok((output_id, count))
    }

    /**
     * ファイルマージ
     * 機能: ソースファイルのセクションをベースファイルに挿入
     *
     * @returns 出力ファイルID
     */
    pub fn merge(
        &mut self,
        step_index: usize,
        base_file: &str,
        source_file: &str,
        start_tag: &str,
        end_tag: &str,
        insert_tag: &str,
        output_file: &str,
    ) -> Result<String, String> {
        // ファイル取得
        let base = self.file_pool.get(base_file)?;
        let source = self.file_pool.get(source_file)?;

        // ソースからセクション抽出
        let sections = extract_sections(&source.content, start_tag, end_tag)?;

        if sections.is_empty() {
            return Err(format!(
                "ソースファイルにタグ '{}' ... '{}' のセクションが見つかりません",
                start_tag, end_tag
            ));
        }

        // セクションを結合
        let insert_content = sections.join("\n");

        // ベースファイルの挿入タグ位置に挿入
        let merged = insert_at_tag(&base.content, insert_tag, &insert_content)?;

        // 出力ファイル作成
        self.file_pool.add(FileEntry {
            id: output_file.to_string(),
            name: format!("{}.txt", output_file),
            content: merged,
            source: FileSource::Generated {
                step_index,
                operation: "merge".to_string(),
            },
            created_at: chrono::Utc::now().to_rfc3339(),
        });

        Ok(output_file.to_string())
    }

    /**
     * セクション統合
     * 機能: 複数ファイルから同一キーのセクションを抽出してファイル生成
     *
     * @returns (生成されたファイルID一覧, 欠損セクション数)
     */
    pub fn section_merge(
        &mut self,
        step_index: usize,
        input_files: &[String],
        start_tag: &str,
        end_tag: &str,
        regex_mode: bool,
        key_prefix: Option<&str>,
        fill_missing: bool,
        output_prefix: Option<&str>,
    ) -> Result<(Vec<String>, usize), String> {
        if input_files.is_empty() {
            return Err("入力ファイルを1つ以上選択してください".to_string());
        }

        let mut sources = Vec::with_capacity(input_files.len());
        let mut contents = Vec::with_capacity(input_files.len());

        for file_id in input_files {
            let file = self.file_pool.get(file_id)?;
            sources.push(SectionMergerSource {
                source_name: file.name.clone(),
                path: file_id.clone(),
                encoding: None,
            });
            contents.push(file.content.clone());
        }

        let extractor = SectionExtractorConfig {
            start_tag: start_tag.to_string(),
            end_tag: end_tag.to_string(),
            regex_mode,
        };

        let options = SectionMergerOptions {
            fill_missing,
            key_prefix: key_prefix.map(|v| v.to_string()),
        };

        let result = merge_loaded_sources(&sources, &contents, &extractor, &options)
            .map_err(|e| e.to_frontend_message())?;

        if result.files.is_empty() {
            return Err("指定したタグでセクションを抽出できませんでした".to_string());
        }

        let missing_count = result.missing_entries.len();
        let mut created_ids = Vec::with_capacity(result.files.len());

        for (idx, section_file) in result.files.into_iter().enumerate() {
            let file_id = build_section_file_id(&section_file.key, output_prefix, idx);
            let file_name = if section_file.file_name.trim().is_empty() {
                format!("{}.txt", file_id)
            } else {
                section_file.file_name.clone()
            };

            self.file_pool.add(FileEntry {
                id: file_id.clone(),
                name: file_name,
                content: section_file.content,
                source: FileSource::Generated {
                    step_index,
                    operation: "section_merge".to_string(),
                },
                created_at: chrono::Utc::now().to_rfc3339(),
            });

            created_ids.push(file_id);
        }

        Ok((created_ids, missing_count))
    }

    /**
     * タグ範囲削除
     * 機能: 指定されたタグで囲まれた範囲を削除
     *
     * @returns (出力ファイルID, 削除回数)
     */
    pub fn delete_range(
        &mut self,
        step_index: usize,
        input_file: &str,
        start_tag: &str,
        end_tag: &str,
        output_mode: &DeleteOutputMode,
    ) -> Result<(String, usize), String> {
        // 入力ファイル取得
        let input = self.file_pool.get(input_file)?;
        let content = input.content.clone();

        // タグ範囲削除
        let (new_content, deleted_count) = delete_tagged_ranges(&content, start_tag, end_tag)?;

        // 出力モードに応じて処理
        let output_id = match output_mode {
            DeleteOutputMode::InPlace => {
                // その場更新
                self.file_pool.update_content(input_file, new_content)?;
                input_file.to_string()
            }
            DeleteOutputMode::NewFile { file_id } => {
                // 新規ファイル作成
                self.file_pool.add(FileEntry {
                    id: file_id.clone(),
                    name: format!("{}.txt", file_id),
                    content: new_content,
                    source: FileSource::Generated {
                        step_index,
                        operation: "delete".to_string(),
                    },
                    created_at: chrono::Utc::now().to_rfc3339(),
                });
                file_id.clone()
            }
        };

        Ok((output_id, deleted_count))
    }

    /**
     * ファイル保存
     * 機能: ファイルプール内のファイルをディスクに保存
     */
    pub fn save_file(
        &self,
        file_id: &str,
        path: &str,
        _encoding: Option<String>,
        overwrite: bool,
    ) -> Result<(), String> {
        // ファイル取得
        let file = self.file_pool.get(file_id)?;

        // 上書き確認
        if !overwrite && std::path::Path::new(path).exists() {
            return Err(format!("ファイル '{}' は既に存在します", path));
        }

        // ファイル保存
        std::fs::write(path, &file.content).map_err(|e| format!("ファイル保存エラー: {}", e))?;

        Ok(())
    }
}

/**
 * タグで囲まれたセクションを抽出
 * 機能: 開始タグと終了タグで囲まれた部分を抽出
 *
 * @param content - 対象テキスト
 * @param start_tag - 開始タグ
 * @param end_tag - 終了タグ
 * @returns セクション配列
 */
pub fn extract_sections(
    content: &str,
    start_tag: &str,
    end_tag: &str,
) -> Result<Vec<String>, String> {
    let mut sections = Vec::new();
    let mut current_pos = 0;

    while let Some(start_idx) = content[current_pos..].find(start_tag) {
        let abs_start = current_pos + start_idx + start_tag.len();

        if let Some(end_idx) = content[abs_start..].find(end_tag) {
            let abs_end = abs_start + end_idx;
            let section = content[abs_start..abs_end].to_string();
            sections.push(section);

            current_pos = abs_end + end_tag.len();
        } else {
            return Err(format!(
                "開始タグ '{}' に対応する終了タグ '{}' が見つかりません",
                start_tag, end_tag
            ));
        }
    }

    Ok(sections)
}

/**
 * 挿入タグの位置にコンテンツを挿入
 * 機能: 指定されたタグを見つけてその位置にコンテンツを挿入
 *
 * @param base_content - ベースとなるテキスト
 * @param insert_tag - 挿入位置を示すタグ
 * @param insert_content - 挿入するコンテンツ
 * @returns 挿入後のテキスト
 */
pub fn insert_at_tag(
    base_content: &str,
    insert_tag: &str,
    insert_content: &str,
) -> Result<String, String> {
    if let Some(tag_pos) = base_content.find(insert_tag) {
        let before = &base_content[..tag_pos];
        let after = &base_content[tag_pos + insert_tag.len()..];

        Ok(format!("{}{}{}", before, insert_content, after))
    } else {
        Err(format!("挿入タグ '{}' が見つかりません", insert_tag))
    }
}

fn build_section_file_id(key: &str, prefix: Option<&str>, index: usize) -> String {
    let trimmed = key.trim();
    if trimmed.is_empty() {
        if let Some(p) = prefix {
            return format!("{}{:03}", p, index + 1);
        }
        return format!("section_{:03}", index + 1);
    }

    match prefix {
        Some(p) if !p.is_empty() => {
            if trimmed.starts_with(p) {
                trimmed.to_string()
            } else {
                format!("{}{}", p, trimmed)
            }
        }
        _ => trimmed.to_string(),
    }
}

/**
 * タグで囲まれた範囲を削除
 * 機能: 開始タグから終了タグまでの範囲を削除
 *
 * @param content - 対象テキスト
 * @param start_tag - 開始タグ
 * @param end_tag - 終了タグ
 * @returns (削除後のテキスト, 削除回数)
 */
pub fn delete_tagged_ranges(
    content: &str,
    start_tag: &str,
    end_tag: &str,
) -> Result<(String, usize), String> {
    let mut result = content.to_string();
    let mut deleted_count = 0;

    loop {
        if let Some(start_idx) = result.find(start_tag) {
            if let Some(end_idx) = result[start_idx..].find(end_tag) {
                let abs_end = start_idx + end_idx + end_tag.len();
                result.replace_range(start_idx..abs_end, "");
                deleted_count += 1;
            } else {
                return Err(format!(
                    "開始タグ '{}' に対応する終了タグ '{}' が見つかりません",
                    start_tag, end_tag
                ));
            }
        } else {
            break;
        }
    }

    Ok((result, deleted_count))
}

/**
 * パイプライン実行
 * 機能: ステップ群を順次実行してファイルプールを更新
 *
 * @param steps - 実行するステップ群
 * @param initial_pool - 初期ファイルプール
 * @returns パイプライン実行結果
 */
pub fn execute_pipeline(
    steps: Vec<FilePoolStep>,
    initial_pool: Option<FilePool>,
) -> Result<PipelineResult, String> {
    let start_time = Instant::now();
    let mut context = PipelineContext::new(initial_pool);

    for (index, step) in steps.iter().enumerate() {
        let step_start = Instant::now();

        let result = match step {
            FilePoolStep::LoadFile {
                path,
                file_id,
                encoding,
            } => {
                let output_files =
                    context.load_file(path.clone(), file_id.clone(), encoding.clone())?;

                StepResult {
                    step_index: index,
                    step_type: "load_file".to_string(),
                    success: true,
                    input_files: vec![],
                    output_files,
                    changes_summary: "1ファイル読み込み".to_string(),
                    duration_ms: step_start.elapsed().as_millis() as u64,
                    error: None,
                }
            }

            FilePoolStep::SplitByTag {
                input_file,
                start_tag,
                end_tag,
                output_mode,
            } => {
                let output_files =
                    context.split_by_tag(index, input_file, start_tag, end_tag, output_mode)?;

                StepResult {
                    step_index: index,
                    step_type: "split_by_tag".to_string(),
                    success: true,
                    input_files: vec![input_file.clone()],
                    output_files: output_files.clone(),
                    changes_summary: format!("{}ファイル生成", output_files.len()),
                    duration_ms: step_start.elapsed().as_millis() as u64,
                    error: None,
                }
            }

            FilePoolStep::Replace {
                input_file,
                pattern,
                replacement,
                is_regex,
                multiline,
                output_mode,
            } => {
                let (output_id, count) = context.replace(
                    index,
                    input_file,
                    pattern,
                    replacement,
                    *is_regex,
                    *multiline,
                    output_mode,
                )?;

                StepResult {
                    step_index: index,
                    step_type: "replace".to_string(),
                    success: true,
                    input_files: vec![input_file.clone()],
                    output_files: vec![output_id],
                    changes_summary: format!("{}箇所置換", count),
                    duration_ms: step_start.elapsed().as_millis() as u64,
                    error: None,
                }
            }

            FilePoolStep::Merge {
                base_file,
                source_file,
                start_tag,
                end_tag,
                insert_tag,
                output_file,
            } => {
                let output_id = context.merge(
                    index,
                    base_file,
                    source_file,
                    start_tag,
                    end_tag,
                    insert_tag,
                    output_file,
                )?;

                StepResult {
                    step_index: index,
                    step_type: "merge".to_string(),
                    success: true,
                    input_files: vec![base_file.clone(), source_file.clone()],
                    output_files: vec![output_id],
                    changes_summary: "マージ完了".to_string(),
                    duration_ms: step_start.elapsed().as_millis() as u64,
                    error: None,
                }
            }

            FilePoolStep::DeleteRange {
                input_file,
                start_tag,
                end_tag,
                output_mode,
            } => {
                let (output_id, count) =
                    context.delete_range(index, input_file, start_tag, end_tag, output_mode)?;

                StepResult {
                    step_index: index,
                    step_type: "delete_range".to_string(),
                    success: true,
                    input_files: vec![input_file.clone()],
                    output_files: vec![output_id],
                    changes_summary: format!("{}範囲削除", count),
                    duration_ms: step_start.elapsed().as_millis() as u64,
                    error: None,
                }
            }

            FilePoolStep::SectionMerge {
                input_files,
                start_tag,
                end_tag,
                regex_mode,
                key_prefix,
                fill_missing,
                output_prefix,
            } => {
                let (output_ids, missing_count) = context.section_merge(
                    index,
                    input_files,
                    start_tag,
                    end_tag,
                    *regex_mode,
                    key_prefix.as_deref(),
                    *fill_missing,
                    output_prefix.as_deref(),
                )?;

                StepResult {
                    step_index: index,
                    step_type: "section_merge".to_string(),
                    success: true,
                    input_files: input_files.clone(),
                    output_files: output_ids.clone(),
                    changes_summary: format!(
                        "{}ファイル生成 (欠損 {} 件)",
                        output_ids.len(),
                        missing_count
                    ),
                    duration_ms: step_start.elapsed().as_millis() as u64,
                    error: None,
                }
            }

            FilePoolStep::SaveFile {
                file_id,
                path,
                encoding,
                overwrite,
            } => {
                context.save_file(file_id, path, encoding.clone(), *overwrite)?;

                StepResult {
                    step_index: index,
                    step_type: "save_file".to_string(),
                    success: true,
                    input_files: vec![file_id.clone()],
                    output_files: vec![],
                    changes_summary: format!("ファイル保存: {}", path),
                    duration_ms: step_start.elapsed().as_millis() as u64,
                    error: None,
                }
            }
        };

        context.step_results.push(result);
    }

    Ok(PipelineResult {
        file_pool: context.file_pool,
        step_results: context.step_results,
        total_duration_ms: start_time.elapsed().as_millis() as u64,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_sections() {
        let content = r#"
Header
<section>
Section 1 content
</section>
Middle
<section>
Section 2 content
</section>
Footer
"#;

        let sections = extract_sections(content, "<section>", "</section>").unwrap();
        assert_eq!(sections.len(), 2);
        assert!(sections[0].contains("Section 1"));
        assert!(sections[1].contains("Section 2"));
    }

    #[test]
    fn test_insert_at_tag() {
        let base = "Header\n@INSERT\nFooter";
        let insert = "Inserted content";

        let result = insert_at_tag(base, "@INSERT", insert).unwrap();
        assert_eq!(result, "Header\nInserted content\nFooter");
    }

    #[test]
    fn test_delete_tagged_ranges() {
        let content = r#"
Keep this
<delete>Remove this</delete>
Keep this too
<delete>Remove this too</delete>
Final
"#;

        let (result, count) = delete_tagged_ranges(content, "<delete>", "</delete>").unwrap();
        assert_eq!(count, 2);
        assert!(!result.contains("Remove this"));
        assert!(result.contains("Keep this"));
    }
}
