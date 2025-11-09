/**
 * 機能: セクション統合（SectionMerger）のコアロジック
 * 理由: 複数ファイルからタグ範囲を抽出し、キー単位で統合する処理をRust側で集約
 * 設計思想:
 *   - 抽出/統合ロジックを純粋関数として分離
 *   - 正規表現/通常文字列の両方に対応
 *   - 欠損セクションの補完やキー整形をオプションで制御
 */
use std::collections::{HashMap, HashSet};

use once_cell::sync::Lazy;
use regex::{Captures, Regex, RegexBuilder};
use serde::{Deserialize, Serialize};

use crate::utils::file_io::FileReader;
use crate::utils::TextTransformError;

/**
 * セクション抽出設定
 *
 * 機能: 開始/終了タグおよび正規表現モードを定義
 * 理由: ファイル毎に共通の抽出条件を指定
 */
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SectionExtractorConfig {
    pub start_tag: String,
    pub end_tag: String,
    #[serde(default)]
    pub regex_mode: bool,
}

/**
 * 入力ファイル情報
 *
 * 機能: ラベルやエンコーディングを含むファイルメタ情報
 * 理由: 統合結果でソース名を表示するため
 */
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SectionMergerSource {
    pub source_name: String,
    pub path: String,
    #[serde(default)]
    pub encoding: Option<String>,
}

/**
 * セクション統合のオプション
 *
 * 機能: 欠損補完やキー整形を制御
 * 理由: 将来のテンプレート拡張にも対応できる柔軟な設計
 */
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SectionMergerOptions {
    #[serde(default = "default_fill_missing")]
    pub fill_missing: bool,
    #[serde(default)]
    pub key_prefix: Option<String>,
}

const fn default_fill_missing() -> bool {
    true
}

impl Default for SectionMergerOptions {
    fn default() -> Self {
        Self {
            fill_missing: true,
            key_prefix: None,
        }
    }
}

/**
 * フロントエンドから受け取るリクエスト
 */
#[derive(Debug, Clone, Deserialize)]
pub struct SectionMergerRequest {
    pub sources: Vec<SectionMergerSource>,
    pub extractor: SectionExtractorConfig,
    #[serde(default)]
    pub options: SectionMergerOptions,
}

/**
 * セクション要素
 *
 * 機能: キー/ソース/内容を1レコードとして保持
 */
#[derive(Debug, Clone, Serialize)]
pub struct Section {
    pub key: String,
    pub source_name: String,
    pub content: String,
}

/**
 * キー単位に生成されるファイル情報
 */
#[derive(Debug, Clone, Serialize)]
pub struct SectionMergeFile {
    pub key: String,
    pub file_name: String,
    pub content: String,
}

/**
 * 欠損セクション情報
 *
 * 機能: どのキー/ソースで内容が見つからなかったかを通知
 */
#[derive(Debug, Clone, Serialize)]
pub struct MissingEntry {
    pub key: String,
    pub source_name: String,
}

/**
 * セクション統合結果
 */
#[derive(Debug, Clone, Serialize)]
pub struct MergeResult {
    pub sections: Vec<Section>,
    pub files: Vec<SectionMergeFile>,
    pub missing_entries: Vec<MissingEntry>,
    pub total_sources: usize,
    pub source_counts: Vec<SectionSourceCount>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SectionSourceCount {
    pub source_name: String,
    pub sections_found: usize,
}

/**
 * キー抽出のためのフォールバック正規表現
 *
 * 機能: p001 のような識別子を自動で検出
 */
static KEY_FALLBACK_REGEX: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)p\d{3,}").unwrap());

/**
 * 外部公開: リクエストを受け取りファイルを読み込んで統合を実行
 */
pub async fn run_section_merger(
    request: SectionMergerRequest,
) -> Result<MergeResult, TextTransformError> {
    if request.sources.is_empty() {
        return Err(TextTransformError::ValidationError(
            "少なくとも1件の入力ファイルを指定してください".to_string(),
        ));
    }

    if request.extractor.start_tag.trim().is_empty() || request.extractor.end_tag.trim().is_empty()
    {
        return Err(TextTransformError::ValidationError(
            "開始タグと終了タグは必須です".to_string(),
        ));
    }

    let mut contents = Vec::with_capacity(request.sources.len());
    for source in &request.sources {
        let text = if let Some(encoding) = &source.encoding {
            FileReader::read_with_encoding(&source.path, encoding).await?
        } else {
            FileReader::read_text(&source.path).await?
        };
        contents.push(text);
    }

    merge_loaded_sources(
        &request.sources,
        &contents,
        &request.extractor,
        &request.options,
    )
}

/**
 * ファイル内容を受け取り、セクションを統合
 */
pub fn merge_loaded_sources(
    sources: &[SectionMergerSource],
    contents: &[String],
    extractor: &SectionExtractorConfig,
    options: &SectionMergerOptions,
) -> Result<MergeResult, TextTransformError> {
    if sources.len() != contents.len() {
        return Err(TextTransformError::UnknownError(
            "入力ファイルと内容の件数が一致しません".to_string(),
        ));
    }

    let mut grouped: HashMap<String, Vec<Option<String>>> = HashMap::new();
    let mut key_order: Vec<String> = Vec::new();
    let mut seen_keys: HashSet<String> = HashSet::new();
    let mut flattened_sections = Vec::new();
    let mut per_source_counts = vec![0usize; sources.len()];

    for (index, (source, content)) in sources.iter().zip(contents.iter()).enumerate() {
        let sections =
            extract_sections_from_text(content, extractor, options.key_prefix.as_deref())?;
        per_source_counts[index] = sections.len();

        for section in sections {
            if seen_keys.insert(section.key.clone()) {
                key_order.push(section.key.clone());
            }

            let entry = grouped
                .entry(section.key.clone())
                .or_insert_with(|| vec![None; sources.len()]);
            entry[index] = Some(section.content.clone());

            flattened_sections.push(Section {
                key: section.key,
                source_name: source.source_name.clone(),
                content: section.content,
            });
        }
    }

    if grouped.is_empty() {
        let summary = format_source_counts(sources, &per_source_counts);
        return Err(TextTransformError::ValidationError(format!(
            "指定されたタグで抽出できるセクションが見つかりませんでした（検出数: {}）",
            summary
        )));
    }

    let mut files = Vec::new();
    let mut missing_entries = Vec::new();

    for key in key_order {
        if let Some(entries) = grouped.get(&key) {
            let content = build_file_content(&key, entries, sources, options.fill_missing);

            files.push(SectionMergeFile {
                key: key.clone(),
                file_name: format!("{}.txt", key),
                content,
            });

            for (source, entry) in sources.iter().zip(entries.iter()) {
                if entry.is_none() {
                    missing_entries.push(MissingEntry {
                        key: key.clone(),
                        source_name: source.source_name.clone(),
                    });
                }
            }
        }
    }

    let source_counts = sources
        .iter()
        .enumerate()
        .map(|(idx, source)| SectionSourceCount {
            source_name: source.source_name.clone(),
            sections_found: per_source_counts[idx],
        })
        .collect();

    Ok(MergeResult {
        sections: flattened_sections,
        files,
        missing_entries,
        total_sources: sources.len(),
        source_counts,
    })
}

/**
 * テキストからセクションを抽出
 *
 * @param key_prefix - 先頭に付与するキー接頭辞（p など）
 */
fn extract_sections_from_text(
    text: &str,
    extractor: &SectionExtractorConfig,
    key_prefix: Option<&str>,
) -> Result<Vec<RawSection>, TextTransformError> {
    if extractor.regex_mode {
        extract_sections_regex(text, extractor, key_prefix)
    } else {
        extract_sections_plain(text, extractor, key_prefix)
    }
}

/**
 * 正規表現モードでの抽出
 */
fn extract_sections_regex(
    text: &str,
    extractor: &SectionExtractorConfig,
    key_prefix: Option<&str>,
) -> Result<Vec<RawSection>, TextTransformError> {
    let start_re = build_regex(&extractor.start_tag)?;
    let end_re = build_regex(&extractor.end_tag)?;

    let mut sections = Vec::new();
    let mut search_index = 0;

    while search_index < text.len() {
        let slice = &text[search_index..];
        let Some(captures) = start_re.captures(slice) else {
            break;
        };
        let matched = captures.get(0).ok_or_else(|| {
            TextTransformError::UnknownError("開始タグの解析に失敗しました".to_string())
        })?;

        let section_start = search_index + matched.end();
        let end_slice = &text[section_start..];
        let Some(end_match) = end_re.find(end_slice) else {
            return Err(TextTransformError::ValidationError(format!(
                "開始タグに対応する終了タグ '{}' が見つかりません",
                extractor.end_tag
            )));
        };

        let section_end = section_start + end_match.start();
        let content = text[section_start..section_end].trim().to_string();
        let key = infer_key(
            Some(&captures),
            matched.as_str(),
            sections.len(),
            key_prefix,
        );
        sections.push(RawSection { key, content });

        search_index = section_start + end_match.end();
    }

    Ok(sections)
}

/**
 * 文字列モードでの抽出
 */
fn extract_sections_plain(
    text: &str,
    extractor: &SectionExtractorConfig,
    key_prefix: Option<&str>,
) -> Result<Vec<RawSection>, TextTransformError> {
    let mut sections = Vec::new();
    let mut search_index = 0;
    let start_tag = extractor.start_tag.as_str();
    let end_tag = extractor.end_tag.as_str();

    while let Some(start_rel) = text[search_index..].find(start_tag) {
        let tag_start = search_index + start_rel;
        let section_start = tag_start + start_tag.len();
        let Some(end_rel) = text[section_start..].find(end_tag) else {
            return Err(TextTransformError::ValidationError(format!(
                "開始タグに対応する終了タグ '{}' が見つかりません",
                extractor.end_tag
            )));
        };

        let section_end = section_start + end_rel;
        let content = text[section_start..section_end].trim().to_string();
        let matched_slice = &text[tag_start..section_start];
        let key = infer_key(None, matched_slice, sections.len(), key_prefix);
        sections.push(RawSection { key, content });

        search_index = section_end + end_tag.len();
    }

    Ok(sections)
}

/**
 * 正規表現ビルダー
 */
fn build_regex(pattern: &str) -> Result<Regex, TextTransformError> {
    RegexBuilder::new(pattern)
        .dot_matches_new_line(true)
        .build()
        .map_err(TextTransformError::from)
}

/**
 * キー抽出ヘルパー
 */
fn infer_key(
    captures: Option<&Captures>,
    matched_text: &str,
    index: usize,
    key_prefix: Option<&str>,
) -> String {
    if let Some(caps) = captures {
        // 1番目以降のキャプチャ優先
        for idx in 1..caps.len() {
            if let Some(value) = caps.get(idx) {
                return finalize_key(value.as_str(), key_prefix, index);
            }
        }

        if let Some(value) = caps.get(0) {
            return finalize_key(value.as_str(), key_prefix, index);
        }
    }

    if let Some(found) = KEY_FALLBACK_REGEX.find(matched_text) {
        return finalize_key(found.as_str(), key_prefix, index);
    }

    finalize_key("", key_prefix, index)
}

/**
 * キーを整形し、必要に応じて接頭辞を付与
 */
fn finalize_key(raw: &str, key_prefix: Option<&str>, index: usize) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return generate_fallback_key(index, key_prefix);
    }

    if let Some(prefix) = key_prefix {
        if trimmed.starts_with(prefix) {
            return trimmed.to_string();
        }
        return format!("{}{}", prefix, trimmed);
    }

    trimmed.to_string()
}

/**
 * 連番キー生成
 */
fn generate_fallback_key(index: usize, key_prefix: Option<&str>) -> String {
    if let Some(prefix) = key_prefix {
        return format!("{}{:03}", prefix, index + 1);
    }
    format!("section_{:03}", index + 1)
}

/**
 * ファイル出力用のテンプレート生成
 */
fn build_file_content(
    key: &str,
    entries: &[Option<String>],
    sources: &[SectionMergerSource],
    fill_missing: bool,
) -> String {
    let mut buffer = String::new();
    buffer.push_str(&format!("# {}\n", key));

    for (source, entry) in sources.iter().zip(entries.iter()) {
        if entry.is_none() && !fill_missing {
            continue;
        }

        buffer.push('\n');
        buffer.push_str(&format!("--- {} ---\n", source.source_name));

        if let Some(content) = entry {
            if !content.trim().is_empty() {
                buffer.push_str(content.trim_end());
                buffer.push('\n');
            }
        }
    }

    if !buffer.ends_with('\n') {
        buffer.push('\n');
    }

    buffer
}

fn format_source_counts(sources: &[SectionMergerSource], counts: &[usize]) -> String {
    sources
        .iter()
        .enumerate()
        .map(|(index, source)| {
            format!(
                "{}: {}件",
                source.source_name,
                counts.get(index).copied().unwrap_or(0)
            )
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/**
 * 内部で扱う生セクション
 */
#[derive(Debug)]
struct RawSection {
    key: String,
    content: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_sources() -> Vec<SectionMergerSource> {
        vec![
            SectionMergerSource {
                source_name: "本文".to_string(),
                path: "body.txt".to_string(),
                encoding: None,
            },
            SectionMergerSource {
                source_name: "表組".to_string(),
                path: "table.txt".to_string(),
                encoding: None,
            },
        ]
    }

    #[test]
    fn test_extract_sections_regex_with_prefix() {
        let config = SectionExtractorConfig {
            start_tag: r"#本文\np\.([0-9]{3})".to_string(),
            end_tag: r"</section>".to_string(),
            regex_mode: true,
        };

        let text = "#本文\np.001\n内容A</section>\n#本文\np.002\n内容B</section>";
        let sections = extract_sections_from_text(text, &config, Some("p")).unwrap();

        assert_eq!(sections.len(), 2);
        assert_eq!(sections[0].key, "p001");
        assert_eq!(sections[1].key, "p002");
    }

    #[test]
    fn test_extract_sections_plain_fallback_key() {
        let config = SectionExtractorConfig {
            start_tag: "<sec>".to_string(),
            end_tag: "</sec>".to_string(),
            regex_mode: false,
        };

        let text = "<sec>本文</sec>\n<sec>二件目</sec>";
        let sections = extract_sections_from_text(text, &config, Some("p")).unwrap();

        assert_eq!(sections.len(), 2);
        assert_eq!(sections[0].key, "p001");
        assert_eq!(sections[1].key, "p002");
    }

    #[test]
    fn test_merge_with_missing_entries() {
        let sources = sample_sources();
        let config = SectionExtractorConfig {
            start_tag: r"#本文\n(p[0-9]{3})".to_string(),
            end_tag: "</sec>".to_string(),
            regex_mode: true,
        };

        let contents = vec![
            "#本文\np001\nA1</sec>\n#本文\np002\nA2</sec>".to_string(),
            "#本文\np001\nB1</sec>".to_string(),
        ];

        let options = SectionMergerOptions {
            fill_missing: true,
            key_prefix: None,
        };

        let result = merge_loaded_sources(&sources, &contents, &config, &options).unwrap();

        assert_eq!(result.sections.len(), 3);
        assert_eq!(result.files.len(), 2);
        assert_eq!(result.missing_entries.len(), 1);
        assert_eq!(result.missing_entries[0].key, "p002");
        assert_eq!(result.missing_entries[0].source_name, "表組");
    }
}
