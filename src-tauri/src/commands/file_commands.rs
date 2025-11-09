/**
 * 機能: ファイル操作に関するTauriコマンド
 * 理由: フロントエンドからファイル読み書きを安全に実行
 * 設計思想:
 *   - フロントエンドから呼び出される薄いラッパー層
 *   - ビジネスロジックはutils/file_io.rsに委譲
 *   - 戻り値はResult<T, String>（Tauriの要件）
 */
use crate::utils::file_io::{FileReader, FileWriter, PathUtils};
use serde::{Deserialize, Serialize};

/**
 * ファイル読み込みリクエスト
 */
#[derive(Debug, Deserialize)]
pub struct ReadFileRequest {
    /// ファイルパス
    pub path: String,
    /// エンコーディング指定（オプション: "utf-8" または "shift-jis"）
    pub encoding: Option<String>,
}

/**
 * ファイル読み込みレスポンス
 */
#[derive(Debug, Serialize)]
pub struct ReadFileResponse {
    /// ファイルの内容
    pub content: String,
    /// ファイルパス（絶対パス）
    pub path: String,
}

/**
 * 複数ファイル読み込みリクエスト
 */
#[derive(Debug, Deserialize)]
pub struct ReadMultipleFilesRequest {
    /// ファイルパスのリスト
    pub paths: Vec<String>,
}

/**
 * 複数ファイル読み込みレスポンス
 */
#[derive(Debug, Serialize)]
pub struct ReadMultipleFilesResponse {
    /// 成功したファイル一覧 (パス, 内容)
    pub files: Vec<FileContent>,
    /// エラーが発生したファイル一覧 (パス, エラーメッセージ)
    pub errors: Vec<FileError>,
}

#[derive(Debug, Serialize)]
pub struct FileContent {
    pub path: String,
    pub content: String,
}

#[derive(Debug, Serialize)]
pub struct FileError {
    pub path: String,
    pub error: String,
}

/**
 * ファイル書き込みリクエスト
 */
#[derive(Debug, Deserialize)]
pub struct WriteFileRequest {
    /// 保存先パス
    pub path: String,
    /// 保存する内容
    pub content: String,
    /// バックアップ作成フラグ（デフォルト: true）
    #[serde(default = "default_true")]
    pub create_backup: bool,
    /// エンコーディング指定（オプション）
    pub encoding: Option<String>,
}

fn default_true() -> bool {
    true
}

/**
 * ファイル書き込みレスポンス
 */
#[derive(Debug, Serialize)]
pub struct WriteFileResponse {
    /// 保存したファイルパス
    pub path: String,
    /// バックアップファイルパス（作成された場合）
    pub backup_path: Option<String>,
    /// 成功メッセージ
    pub message: String,
}

/**
 * 【Tauriコマンド】ファイルを読み込む
 *
 * # Arguments
 * * `request` - 読み込みリクエスト
 *
 * # Returns
 * * `Result<ReadFileResponse, String>` - ファイル内容またはエラーメッセージ
 *
 * # フロントエンドからの呼び出し例
 * ```typescript
 * const response = await invoke<ReadFileResponse>('read_file', {
 *   request: {
 *     path: '/path/to/file.txt',
 *     encoding: 'utf-8' // オプション
 *   }
 * });
 * console.log(response.content);
 * ```
 */
#[tauri::command]
pub async fn read_file(request: ReadFileRequest) -> Result<ReadFileResponse, String> {
    // パス検証
    let path = PathUtils::validate_file_path(&request.path).map_err(|e| e.to_frontend_message())?;

    // ファイル読み込み
    let content = if let Some(encoding) = request.encoding {
        FileReader::read_with_encoding(&path, &encoding)
            .await
            .map_err(|e| e.to_frontend_message())?
    } else {
        FileReader::read_text(&path)
            .await
            .map_err(|e| e.to_frontend_message())?
    };

    Ok(ReadFileResponse {
        content,
        path: path.display().to_string(),
    })
}

/**
 * 【Tauriコマンド】複数ファイルを一括読み込み
 *
 * # Arguments
 * * `request` - 複数ファイル読み込みリクエスト
 *
 * # Returns
 * * `Result<ReadMultipleFilesResponse, String>` - 成功/失敗ファイル一覧
 *
 * # 注意
 * 一部のファイルが読み込み失敗してもエラーにせず、errorsフィールドに格納
 */
#[tauri::command]
pub async fn read_multiple_files(
    request: ReadMultipleFilesRequest,
) -> Result<ReadMultipleFilesResponse, String> {
    let mut files = Vec::new();
    let mut errors = Vec::new();

    for path_str in request.paths {
        match PathUtils::validate_file_path(&path_str) {
            Ok(path) => match FileReader::read_text(&path).await {
                Ok(content) => {
                    files.push(FileContent {
                        path: path.display().to_string(),
                        content,
                    });
                }
                Err(e) => {
                    errors.push(FileError {
                        path: path_str,
                        error: e.to_frontend_message(),
                    });
                }
            },
            Err(e) => {
                errors.push(FileError {
                    path: path_str,
                    error: e.to_frontend_message(),
                });
            }
        }
    }

    Ok(ReadMultipleFilesResponse { files, errors })
}

/**
 * 【Tauriコマンド】ファイルに書き込む
 *
 * # Arguments
 * * `request` - 書き込みリクエスト
 *
 * # Returns
 * * `Result<WriteFileResponse, String>` - 保存結果またはエラーメッセージ
 *
 * # フロントエンドからの呼び出し例
 * ```typescript
 * const response = await invoke<WriteFileResponse>('write_file', {
 *   request: {
 *     path: '/path/to/output.txt',
 *     content: 'Hello, World!',
 *     create_backup: true,
 *     encoding: 'utf-8'
 *   }
 * });
 * console.log(response.message);
 * ```
 */
#[tauri::command]
pub async fn write_file(request: WriteFileRequest) -> Result<WriteFileResponse, String> {
    // パス検証
    let path = PathUtils::validate_file_path(&request.path).map_err(|e| e.to_frontend_message())?;

    // 親ディレクトリの確認・作成
    PathUtils::ensure_parent_dir(&path)
        .await
        .map_err(|e| e.to_frontend_message())?;

    // バックアップパス（作成された場合）
    let backup_path = if request.create_backup && path.exists() {
        Some(format!(
            "{}.backup.{}",
            path.display(),
            chrono::Local::now().format("%Y%m%d_%H%M%S")
        ))
    } else {
        None
    };

    // ファイル書き込み
    if let Some(encoding) = request.encoding {
        FileWriter::write_with_encoding(&path, &request.content, &encoding, request.create_backup)
            .await
            .map_err(|e| e.to_frontend_message())?;
    } else {
        FileWriter::write_text(&path, &request.content, request.create_backup)
            .await
            .map_err(|e| e.to_frontend_message())?;
    }

    Ok(WriteFileResponse {
        path: path.display().to_string(),
        backup_path,
        message: "ファイルの保存に成功しました".to_string(),
    })
}

/**
 * 【Tauriコマンド】ファイルの存在確認
 *
 * # Arguments
 * * `path` - 確認するファイルパス
 *
 * # Returns
 * * `Result<bool, String>` - ファイルが存在するかどうか
 */
#[tauri::command]
pub async fn file_exists(path: String) -> Result<bool, String> {
    let path = PathUtils::validate_file_path(&path).map_err(|e| e.to_frontend_message())?;

    Ok(path.exists() && path.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_create_backup() {
        assert_eq!(default_true(), true);
    }
}
