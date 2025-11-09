/**
 * 機能: テキスト変換処理の型定義
 * 理由: フロントエンドとバックエンド間のデータ構造を明確化
 * 設計思想:
 *   - Serialize/Deserializeでフロントエンドとのデータ交換
 *   - パイプライン処理を可能にする柔軟な型設計
 */
use serde::{Deserialize, Serialize};

/**
 * テキスト変換ステップ
 * 理由: パイプライン内の各変換処理を表現
 */
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum TransformStep {
    /// 正規表現置換
    RegexReplace {
        pattern: String,
        replacement: String,
        #[serde(default)]
        case_insensitive: bool,
        #[serde(default)]
        multiline: bool,
    },

    /// 大文字小文字変換
    CaseConvert { mode: CaseMode },

    /// 行フィルタリング（条件に合う行を抽出または削除）
    LineFilter {
        pattern: String,
        #[serde(default = "default_true")]
        keep_matching: bool,
        #[serde(default)]
        use_regex: bool,
    },

    /// 行番号追加
    AddLineNumbers {
        #[serde(default = "default_one")]
        start_from: usize,
        #[serde(default = "default_line_number_format")]
        format: String, // 例: "{}: " → "1: text"
    },

    /// トリム（空白削除）
    Trim { mode: TrimMode },

    /// テキスト結合（複数テキストを1つに）
    Join {
        #[serde(default = "default_newline")]
        separator: String,
    },

    /// 空行削除
    RemoveEmptyLines,

    /// 行の並び替え
    SortLines {
        #[serde(default)]
        descending: bool,
        #[serde(default)]
        case_sensitive: bool,
    },

    /// 重複行削除
    RemoveDuplicateLines {
        #[serde(default)]
        case_sensitive: bool,
    },

    /// プレフィックス/サフィックス追加
    AddPrefix {
        prefix: String,
        #[serde(default)]
        skip_empty_lines: bool,
    },

    AddSuffix {
        suffix: String,
        #[serde(default)]
        skip_empty_lines: bool,
    },
}

/**
 * 大文字小文字変換モード
 */
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CaseMode {
    /// 全て大文字
    Upper,
    /// 全て小文字
    Lower,
    /// タイトルケース（各単語の先頭を大文字）
    Title,
    /// センテンスケース（各文の先頭を大文字）
    Sentence,
}

/**
 * トリムモード
 */
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrimMode {
    /// 両端の空白を削除
    Both,
    /// 先頭の空白のみ削除
    Start,
    /// 末尾の空白のみ削除
    End,
    /// 各行の両端の空白を削除
    Lines,
}

/**
 * テキスト変換パイプライン
 * 理由: 複数のステップを順序通りに実行
 */
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransformPipeline {
    /// パイプライン名
    pub name: String,
    /// 説明（オプション）
    pub description: Option<String>,
    /// 変換ステップのリスト
    pub steps: Vec<TransformStep>,
    /// 作成日時（ISO 8601形式）
    #[serde(default)]
    pub created_at: Option<String>,
}

/**
 * テキスト変換リクエスト
 */
#[derive(Debug, Deserialize)]
pub struct TransformTextRequest {
    /// 入力テキスト
    pub input: String,
    /// 変換ステップ
    pub steps: Vec<TransformStep>,
}

/**
 * テキスト変換レスポンス
 */
#[derive(Debug, Serialize)]
pub struct TransformTextResponse {
    /// 変換後のテキスト
    pub output: String,
    /// 処理されたステップ数
    pub steps_processed: usize,
    /// 処理時間（ミリ秒）
    pub processing_time_ms: u128,
}

/**
 * パイプライン実行リクエスト
 */
#[derive(Debug, Deserialize)]
pub struct RunPipelineRequest {
    /// 入力テキスト
    pub input: String,
    /// パイプライン定義
    pub pipeline: TransformPipeline,
}

/**
 * パイプライン実行レスポンス
 */
#[derive(Debug, Serialize)]
pub struct RunPipelineResponse {
    /// 変換後のテキスト
    pub output: String,
    /// パイプライン名
    pub pipeline_name: String,
    /// 処理されたステップ数
    pub steps_processed: usize,
    /// 処理時間（ミリ秒）
    pub processing_time_ms: u128,
    /// 各ステップの処理ログ
    pub step_logs: Vec<StepLog>,
}

/**
 * ステップ処理ログ
 * 理由: 各ステップの実行結果を記録
 */
#[derive(Debug, Serialize)]
pub struct StepLog {
    /// ステップ番号（0始まり）
    pub step_number: usize,
    /// ステップ名
    pub step_name: String,
    /// 成功/失敗
    pub success: bool,
    /// メッセージ（エラー時はエラーメッセージ）
    pub message: Option<String>,
    /// 処理時間（ミリ秒）
    pub processing_time_ms: u128,
}

/**
 * パイプライン保存リクエスト
 */
#[derive(Debug, Deserialize)]
pub struct SavePipelineRequest {
    /// パイプライン定義
    pub pipeline: TransformPipeline,
    /// 保存先パス
    pub path: String,
}

/**
 * パイプライン保存レスポンス
 */
#[derive(Debug, Serialize)]
pub struct SavePipelineResponse {
    /// 保存されたパス
    pub path: String,
    /// 成功メッセージ
    pub message: String,
}

/**
 * パイプライン読み込みリクエスト
 */
#[derive(Debug, Deserialize)]
pub struct LoadPipelineRequest {
    /// 読み込み元パス
    pub path: String,
}

/**
 * パイプライン読み込みレスポンス
 */
#[derive(Debug, Serialize)]
pub struct LoadPipelineResponse {
    /// 読み込まれたパイプライン
    pub pipeline: TransformPipeline,
}

// デフォルト値関数
fn default_true() -> bool {
    true
}

fn default_one() -> usize {
    1
}

fn default_newline() -> String {
    "\n".to_string()
}

fn default_line_number_format() -> String {
    "{}: ".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transform_step_serialization() {
        let step = TransformStep::RegexReplace {
            pattern: r"\d+".to_string(),
            replacement: "X".to_string(),
            case_insensitive: false,
            multiline: false,
        };

        let json = serde_json::to_string(&step).unwrap();
        assert!(json.contains("regex_replace"));
        assert!(json.contains(r"\d+"));
    }

    #[test]
    fn test_pipeline_creation() {
        let pipeline = TransformPipeline {
            name: "Test Pipeline".to_string(),
            description: Some("テストパイプライン".to_string()),
            steps: vec![
                TransformStep::Trim {
                    mode: TrimMode::Both,
                },
                TransformStep::RemoveEmptyLines,
            ],
            created_at: None,
        };

        assert_eq!(pipeline.steps.len(), 2);
        assert_eq!(pipeline.name, "Test Pipeline");
    }
}
