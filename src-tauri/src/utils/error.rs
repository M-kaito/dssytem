/**
 * 機能: テキスト加工モジュールのエラー型定義
 * 理由: 型安全なエラーハンドリングとフロントエンドへの詳細なエラー情報提供
 * 設計思想:
 *   - thiserrorを使用した簡潔なエラー型定義
 *   - 各エラーケースに対応した具体的なバリアント
 *   - エラーメッセージは日本語で分かりやすく
 *   - 他のエラー型からの自動変換対応（From trait）
 */
use thiserror::Error;

/**
 * テキスト加工処理全般で発生するエラー
 */
#[derive(Debug, Error)]
pub enum TextTransformError {
    /// ファイル読み込みエラー
    #[error("ファイルの読み込みに失敗しました: {0}")]
    FileReadError(String),

    /// ファイル書き込みエラー
    #[error("ファイルの書き込みに失敗しました: {0}")]
    FileWriteError(String),

    /// ファイルが見つからない
    #[error("ファイルが見つかりません: {0}")]
    FileNotFound(String),

    /// パス操作エラー
    #[error("パス操作エラー: {0}")]
    PathError(String),

    /// エンコーディングエラー
    #[error("エンコーディングエラー: {0}")]
    EncodingError(String),

    /// 正規表現エラー（regex::Error から自動変換）
    #[error("正規表現エラー: {0}")]
    RegexError(#[from] regex::Error),

    /// 正規表現パターンが無効
    #[error("正規表現パターンが無効です: {0}")]
    InvalidRegexPattern(String),

    /// パイプライン実行エラー（将来使用予定）
    #[allow(dead_code)]
    #[error("パイプライン実行エラー: {0}")]
    PipelineError(String),

    /// パイプラインステップエラー（ステップ番号と詳細）
    #[error("パイプラインステップ {step} でエラーが発生しました: {message}")]
    PipelineStepError { step: usize, message: String },

    /// 変換処理エラー（将来使用予定）
    #[allow(dead_code)]
    #[error("変換処理エラー: {0}")]
    TransformError(String),

    /// JSON解析エラー（serde_json::Error から自動変換）
    #[error("JSON解析エラー: {0}")]
    JsonError(#[from] serde_json::Error),

    /// 入力検証エラー（将来使用予定）
    #[allow(dead_code)]
    #[error("入力検証エラー: {0}")]
    ValidationError(String),

    /// I/Oエラー（std::io::Error から自動変換）
    #[error("I/Oエラー: {0}")]
    IoError(#[from] std::io::Error),

    /// その他のエラー
    #[error("予期しないエラーが発生しました: {0}")]
    UnknownError(String),
}

/**
 * ファイルI/O操作で発生するエラー
 * 理由: ファイル操作に特化したエラー型で、より詳細な情報を提供
 */
#[derive(Debug, Error)]
pub enum FileIoError {
    /// ファイルが存在しない（将来使用予定）
    #[allow(dead_code)]
    #[error("ファイルが存在しません: {path}")]
    NotFound { path: String },

    /// ファイルへのアクセス権限がない（将来使用予定）
    #[allow(dead_code)]
    #[error("ファイルへのアクセス権限がありません: {path}")]
    PermissionDenied { path: String },

    /// ファイルが既に存在する（将来使用予定）
    #[allow(dead_code)]
    #[error("ファイルが既に存在します: {path}")]
    AlreadyExists { path: String },

    /// ディレクトリではなくファイルが期待される
    #[error("ディレクトリではなくファイルが期待されます: {path}")]
    NotAFile { path: String },

    /// ファイルではなくディレクトリが期待される（将来使用予定）
    #[allow(dead_code)]
    #[error("ファイルではなくディレクトリが期待されます: {path}")]
    NotADirectory { path: String },

    /// バックアップ作成エラー
    #[error("バックアップの作成に失敗しました: {path}")]
    BackupError { path: String },

    /// I/Oエラー
    #[error("I/Oエラー: {0}")]
    IoError(#[from] std::io::Error),
}

/**
 * Tauri コマンド用のエラー変換
 * 理由: TauriコマンドはResult<T, String>を返す必要があるため、
 *       カスタムエラー型を文字列に変換する
 */
impl TextTransformError {
    /// エラーをフロントエンド用の文字列に変換
    pub fn to_frontend_message(&self) -> String {
        self.to_string()
    }
}

impl FileIoError {
    /// エラーをフロントエンド用の文字列に変換（将来使用予定）
    #[allow(dead_code)]
    pub fn to_frontend_message(&self) -> String {
        self.to_string()
    }
}

/**
 * FileIoError から TextTransformError への変換
 * 理由: ファイルI/Oエラーをテキスト変換エラーとして扱えるようにする
 */
impl From<FileIoError> for TextTransformError {
    fn from(error: FileIoError) -> Self {
        match error {
            FileIoError::NotFound { path } => TextTransformError::FileNotFound(path),
            FileIoError::PermissionDenied { path } => {
                TextTransformError::FileReadError(format!("アクセス権限がありません: {}", path))
            }
            FileIoError::IoError(e) => TextTransformError::IoError(e),
            _ => TextTransformError::UnknownError(error.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display() {
        let error = TextTransformError::FileNotFound("test.txt".to_string());
        assert_eq!(error.to_string(), "ファイルが見つかりません: test.txt");
    }

    #[test]
    fn test_pipeline_step_error() {
        let error = TextTransformError::PipelineStepError {
            step: 3,
            message: "正規表現が無効です".to_string(),
        };
        assert_eq!(
            error.to_string(),
            "パイプラインステップ 3 でエラーが発生しました: 正規表現が無効です"
        );
    }

    #[test]
    fn test_fileio_to_transform_error() {
        let file_error = FileIoError::NotFound {
            path: "missing.txt".to_string(),
        };
        let transform_error: TextTransformError = file_error.into();
        assert_eq!(
            transform_error.to_string(),
            "ファイルが見つかりません: missing.txt"
        );
    }
}
