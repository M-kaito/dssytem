/**
 * 機能: ファイルプール方式のパイプライン処理システム
 * 理由: 複数ファイルの動的な生成・管理に対応
 * 設計思想:
 *   - ファイルプールでファイル群を一元管理
 *   - パイプライン実行でファイルが動的に増減
 *   - 各ファイルに一意のIDを割り当て
 */
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/**
 * ファイルプール
 * 機能: パイプライン処理中のファイル群を管理
 * 理由: 分割・結合でファイルが動的に増減するため
 */
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilePool {
    /// ファイルID → ファイルエントリのマップ
    pub files: HashMap<String, FileEntry>,
}

impl FilePool {
    /// 新しいファイルプールを作成
    pub fn new() -> Self {
        Self {
            files: HashMap::new(),
        }
    }

    /// ファイルを追加
    pub fn add(&mut self, entry: FileEntry) {
        self.files.insert(entry.id.clone(), entry);
    }

    /// ファイルを取得（参照）
    pub fn get(&self, file_id: &str) -> Result<&FileEntry, String> {
        self.files
            .get(file_id)
            .ok_or_else(|| format!("ファイル '{}' が見つかりません", file_id))
    }

    /// ファイルを取得（可変参照）
    pub fn get_mut(&mut self, file_id: &str) -> Result<&mut FileEntry, String> {
        self.files
            .get_mut(file_id)
            .ok_or_else(|| format!("ファイル '{}' が見つかりません", file_id))
    }

    /// ファイルの内容を更新
    pub fn update_content(&mut self, file_id: &str, content: String) -> Result<(), String> {
        let entry = self.get_mut(file_id)?;
        entry.content = content;
        Ok(())
    }

    /// ファイルを削除
    pub fn remove(&mut self, file_id: &str) -> Result<FileEntry, String> {
        self.files
            .remove(file_id)
            .ok_or_else(|| format!("ファイル '{}' が見つかりません", file_id))
    }

    /// すべてのファイルIDを取得
    pub fn list_ids(&self) -> Vec<String> {
        self.files.keys().cloned().collect()
    }
}

impl Default for FilePool {
    fn default() -> Self {
        Self::new()
    }
}

/**
 * ファイルエントリ
 * 機能: ファイルプール内の個別ファイル情報
 */
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEntry {
    /// ファイルID（file1, sec1, merged等）
    pub id: String,
    /// 表示名（ファイル名）
    pub name: String,
    /// ファイル内容
    pub content: String,
    /// ファイルの由来
    pub source: FileSource,
    /// 作成日時（ISO 8601形式）
    pub created_at: String,
}

/**
 * ファイルの由来
 * 機能: ファイルがどのように生成されたかを記録
 * 理由: トレーサビリティとデバッグのため
 */
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum FileSource {
    /// ユーザーが読み込んだファイル
    Loaded { path: String },

    /// パイプライン実行で生成されたファイル
    Generated {
        step_index: usize,
        operation: String,
    },
}

/**
 * ファイルプール方式のパイプラインステップ
 * 機能: ファイルIDベースの変換操作
 * 理由: 複数ファイルの動的な管理に対応
 */
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum FilePoolStep {
    /// ファイル読み込み
    LoadFile {
        path: String,
        file_id: String,
        #[serde(default)]
        encoding: Option<String>,
    },

    /// タグによるファイル分割
    SplitByTag {
        input_file: String,
        start_tag: String,
        end_tag: String,
        output_mode: SplitOutputMode,
    },

    /// 検索置換
    Replace {
        input_file: String,
        pattern: String,
        replacement: String,
        #[serde(default)]
        is_regex: bool,
        #[serde(default)]
        multiline: bool,
        output_mode: ReplaceOutputMode,
    },

    /// ファイルマージ（タグベース）
    Merge {
        base_file: String,
        source_file: String,
        start_tag: String,
        end_tag: String,
        insert_tag: String,
        output_file: String,
    },

    /// タグ範囲削除
    DeleteRange {
        input_file: String,
        start_tag: String,
        end_tag: String,
        output_mode: DeleteOutputMode,
    },

    /// セクション統合
    SectionMerge {
        input_files: Vec<String>,
        start_tag: String,
        end_tag: String,
        #[serde(default)]
        regex_mode: bool,
        #[serde(default)]
        key_prefix: Option<String>,
        #[serde(default = "default_true")]
        fill_missing: bool,
        #[serde(default)]
        output_prefix: Option<String>,
    },

    /// ファイル保存
    SaveFile {
        file_id: String,
        path: String,
        #[serde(default)]
        encoding: Option<String>,
        #[serde(default)]
        overwrite: bool,
    },
}

fn default_true() -> bool {
    true
}

/**
 * 分割時の出力モード
 */
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum SplitOutputMode {
    /// 自動命名（プレフィックス + 連番）
    Auto { prefix: String },
}

/**
 * 置換時の出力モード
 */
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum ReplaceOutputMode {
    /// その場更新
    InPlace,
    /// 新規ファイル作成
    NewFile { file_id: String },
}

/**
 * 削除時の出力モード
 */
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum DeleteOutputMode {
    /// その場更新
    InPlace,
    /// 新規ファイル作成
    NewFile { file_id: String },
}

/**
 * ステップ実行結果
 * 機能: 各ステップの実行結果を記録
 * 理由: プレビューとログ表示のため
 */
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepResult {
    /// ステップ番号（0始まり）
    pub step_index: usize,
    /// ステップ種別
    pub step_type: String,
    /// 成功/失敗
    pub success: bool,
    /// 入力ファイルID群
    pub input_files: Vec<String>,
    /// 出力ファイルID群
    pub output_files: Vec<String>,
    /// 変更内容サマリ
    pub changes_summary: String,
    /// 処理時間（ミリ秒）
    pub duration_ms: u64,
    /// エラーメッセージ（失敗時）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/**
 * パイプライン実行結果
 * 機能: パイプライン全体の実行結果を保持
 */
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineResult {
    /// 実行後のファイルプール
    pub file_pool: FilePool,
    /// 各ステップの実行結果
    pub step_results: Vec<StepResult>,
    /// 総処理時間（ミリ秒）
    pub total_duration_ms: u64,
}

/**
 * パイプライン実行リクエスト
 */
#[derive(Debug, Deserialize)]
pub struct ExecutePipelineRequest {
    /// 実行するステップ群
    pub steps: Vec<FilePoolStep>,
    /// 初期ファイルプール（オプション）
    #[serde(default)]
    pub initial_pool: Option<FilePool>,
}

/**
 * プレビューリクエスト
 * 機能: 単一ステップの実行結果をプレビュー
 */
#[derive(Debug, Deserialize)]
pub struct PreviewStepRequest {
    /// 現在のファイルプール
    pub file_pool: FilePool,
    /// プレビューするステップ
    pub step: FilePoolStep,
}

/**
 * プレビューレスポンス
 */
#[derive(Debug, Serialize)]
pub struct PreviewStepResponse {
    /// プレビュー後のファイルプール
    pub file_pool: FilePool,
    /// ステップ実行結果
    pub result: StepResult,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_file_pool_operations() {
        let mut pool = FilePool::new();

        // ファイル追加
        pool.add(FileEntry {
            id: "file1".to_string(),
            name: "test.txt".to_string(),
            content: "Hello, World!".to_string(),
            source: FileSource::Loaded {
                path: "/path/to/test.txt".to_string(),
            },
            created_at: "2024-01-01T00:00:00Z".to_string(),
        });

        // ファイル取得
        let file = pool.get("file1").unwrap();
        assert_eq!(file.content, "Hello, World!");

        // 内容更新
        pool.update_content("file1", "Updated content".to_string())
            .unwrap();
        let file = pool.get("file1").unwrap();
        assert_eq!(file.content, "Updated content");

        // ファイル削除
        let removed = pool.remove("file1").unwrap();
        assert_eq!(removed.id, "file1");
        assert!(pool.get("file1").is_err());
    }

    #[test]
    fn test_step_serialization() {
        let step = FilePoolStep::SplitByTag {
            input_file: "file1".to_string(),
            start_tag: "<section>".to_string(),
            end_tag: "</section>".to_string(),
            output_mode: SplitOutputMode::Auto {
                prefix: "sec".to_string(),
            },
        };

        let json = serde_json::to_string(&step).unwrap();
        assert!(json.contains("split_by_tag"));
        assert!(json.contains("<section>"));
    }
}
