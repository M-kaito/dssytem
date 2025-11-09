/**
 * 機能: ファイルI/Oユーティリティ
 * 理由: テキストファイルの読み書きを安全かつ効率的に処理
 * 設計思想:
 *   - エンコーディング自動検出（UTF-8, Shift-JIS対応）
 *   - バックアップ機能付きファイル保存
 *   - 非同期I/O対応（Tokio使用）
 *   - Result型による安全なエラーハンドリング
 */
use crate::utils::error::{FileIoError, TextTransformError};
use encoding_rs::{SHIFT_JIS, UTF_8};
use std::path::{Path, PathBuf};
use tokio::fs;
use tokio::io::AsyncWriteExt;

/**
 * ファイル読み込みユーティリティ
 * 機能: エンコーディング自動検出とテキスト読み込み
 */
pub struct FileReader;

impl FileReader {
    /**
     * ファイルを読み込み、エンコーディングを自動検出してStringに変換
     *
     * # Arguments
     * * `path` - 読み込むファイルのパス
     *
     * # Returns
     * * `Result<String, TextTransformError>` - 読み込んだテキストまたはエラー
     *
     * # Examples
     * ```
     * let content = FileReader::read_text("test.txt").await?;
     * ```
     */
    pub async fn read_text<P: AsRef<Path>>(path: P) -> Result<String, TextTransformError> {
        let path = path.as_ref();
        let path_str = path.display().to_string();

        // ファイルの存在確認
        if !path.exists() {
            return Err(TextTransformError::FileNotFound(path_str));
        }

        // ファイルかどうか確認
        if !path.is_file() {
            return Err(FileIoError::NotAFile { path: path_str }.into());
        }

        // バイナリデータとして読み込み
        let bytes = fs::read(path)
            .await
            .map_err(|e| TextTransformError::FileReadError(format!("{}: {}", path_str, e)))?;

        // エンコーディング検出とデコード
        let text = Self::detect_and_decode(&bytes)?;

        Ok(text)
    }

    /**
     * 複数ファイルを一括読み込み（将来使用予定）
     *
     * # Arguments
     * * `paths` - 読み込むファイルパスのリスト
     *
     * # Returns
     * * `Result<Vec<(String, String)>, TextTransformError>` - (パス, 内容) のタプルのベクタ
     */
    #[allow(dead_code)]
    pub async fn read_multiple<P: AsRef<Path>>(
        paths: Vec<P>,
    ) -> Result<Vec<(String, String)>, TextTransformError> {
        let mut results = Vec::new();

        for path in paths {
            let path_ref = path.as_ref();
            let path_str = path_ref.display().to_string();
            let content = Self::read_text(path_ref).await?;
            results.push((path_str, content));
        }

        Ok(results)
    }

    /**
     * エンコーディング自動検出とデコード
     * 理由: UTF-8とShift-JISを自動判定し、適切にデコード
     *
     * # Arguments
     * * `bytes` - バイナリデータ
     *
     * # Returns
     * * `Result<String, TextTransformError>` - デコードされたテキスト
     */
    fn detect_and_decode(bytes: &[u8]) -> Result<String, TextTransformError> {
        // UTF-8として試みる
        if let Ok(text) = std::str::from_utf8(bytes) {
            return Ok(text.to_string());
        }

        // Shift-JISとして試みる
        let (decoded, _encoding_used, had_errors) = SHIFT_JIS.decode(bytes);

        if had_errors {
            return Err(TextTransformError::EncodingError(
                "エンコーディングの検出に失敗しました（UTF-8, Shift-JISいずれでもない）"
                    .to_string(),
            ));
        }

        Ok(decoded.to_string())
    }

    /**
     * エンコーディングを明示的に指定して読み込み
     *
     * # Arguments
     * * `path` - ファイルパス
     * * `encoding` - エンコーディング（"utf-8" または "shift-jis"）
     *
     * # Returns
     * * `Result<String, TextTransformError>` - デコードされたテキスト
     */
    pub async fn read_with_encoding<P: AsRef<Path>>(
        path: P,
        encoding: &str,
    ) -> Result<String, TextTransformError> {
        let bytes = fs::read(path.as_ref())
            .await
            .map_err(|e| TextTransformError::FileReadError(format!("{}", e)))?;

        let enc = match encoding.to_lowercase().as_str() {
            "utf-8" | "utf8" => UTF_8,
            "shift-jis" | "shift_jis" | "sjis" => SHIFT_JIS,
            _ => {
                return Err(TextTransformError::EncodingError(format!(
                    "サポートされていないエンコーディング: {}",
                    encoding
                )))
            }
        };

        let (decoded, _, had_errors) = enc.decode(&bytes);

        if had_errors {
            return Err(TextTransformError::EncodingError(format!(
                "{}でのデコードに失敗しました",
                encoding
            )));
        }

        Ok(decoded.to_string())
    }
}

/**
 * ファイル書き込みユーティリティ
 * 機能: バックアップ機能付きファイル保存
 */
pub struct FileWriter;

impl FileWriter {
    /**
     * テキストをファイルに書き込み（UTF-8エンコーディング）
     *
     * # Arguments
     * * `path` - 保存先パス
     * * `content` - 保存するテキスト
     * * `create_backup` - バックアップを作成するか
     *
     * # Returns
     * * `Result<(), TextTransformError>` - 成功またはエラー
     */
    pub async fn write_text<P: AsRef<Path>>(
        path: P,
        content: &str,
        create_backup: bool,
    ) -> Result<(), TextTransformError> {
        let path = path.as_ref();
        let path_str = path.display().to_string();

        // バックアップ作成
        if create_backup && path.exists() {
            Self::create_backup(path).await?;
        }

        // ファイル書き込み
        let mut file = fs::File::create(path)
            .await
            .map_err(|e| TextTransformError::FileWriteError(format!("{}: {}", path_str, e)))?;

        file.write_all(content.as_bytes())
            .await
            .map_err(|e| TextTransformError::FileWriteError(format!("{}: {}", path_str, e)))?;

        Ok(())
    }

    /**
     * エンコーディングを指定してファイル書き込み
     *
     * # Arguments
     * * `path` - 保存先パス
     * * `content` - 保存するテキスト
     * * `encoding` - エンコーディング（"utf-8" または "shift-jis"）
     * * `create_backup` - バックアップを作成するか
     */
    pub async fn write_with_encoding<P: AsRef<Path>>(
        path: P,
        content: &str,
        encoding: &str,
        create_backup: bool,
    ) -> Result<(), TextTransformError> {
        let path = path.as_ref();

        // バックアップ作成
        if create_backup && path.exists() {
            Self::create_backup(path).await?;
        }

        let enc = match encoding.to_lowercase().as_str() {
            "utf-8" | "utf8" => UTF_8,
            "shift-jis" | "shift_jis" | "sjis" => SHIFT_JIS,
            _ => {
                return Err(TextTransformError::EncodingError(format!(
                    "サポートされていないエンコーディング: {}",
                    encoding
                )))
            }
        };

        let (encoded, _, had_errors) = enc.encode(content);

        if had_errors {
            return Err(TextTransformError::EncodingError(format!(
                "{}でのエンコードに失敗しました",
                encoding
            )));
        }

        let mut file = fs::File::create(path)
            .await
            .map_err(|e| TextTransformError::FileWriteError(format!("{}", e)))?;

        file.write_all(&encoded)
            .await
            .map_err(|e| TextTransformError::FileWriteError(format!("{}", e)))?;

        Ok(())
    }

    /**
     * バックアップファイル作成
     * 理由: ファイル上書き時の安全策として元ファイルを保存
     *
     * # Arguments
     * * `path` - バックアップ対象ファイル
     *
     * # Returns
     * * `Result<(), TextTransformError>` - 成功またはエラー
     */
    async fn create_backup<P: AsRef<Path>>(path: P) -> Result<(), TextTransformError> {
        let path = path.as_ref();
        let backup_name = Self::generate_backup_file_name(path);
        let backup_path = if let Some(project_root) = PathUtils::find_project_root(path) {
            let mut base = project_root.join(".Backup");
            if let Ok(relative) = path.strip_prefix(&project_root) {
                if let Some(parent) = relative.parent() {
                    base = base.join(parent);
                }
            }
            base.join(backup_name)
        } else {
            path.with_file_name(backup_name)
        };

        if let Some(parent) = backup_path.parent() {
            fs::create_dir_all(parent)
                .await
                .map_err(|_e| FileIoError::BackupError {
                    path: parent.display().to_string(),
                })?;
        }

        fs::copy(path, &backup_path)
            .await
            .map_err(|_e| FileIoError::BackupError {
                path: path.display().to_string(),
            })?;

        Ok(())
    }

    fn generate_backup_file_name(path: &Path) -> String {
        let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S");
        let file_stem = path.file_stem().unwrap_or_default().to_string_lossy();
        let extension = path.extension().unwrap_or_default().to_string_lossy();

        if extension.is_empty() {
            format!("{}.backup.{}", file_stem, timestamp)
        } else {
            format!("{}.backup.{}.{}", file_stem, timestamp, extension)
        }
    }
}

/**
 * パス操作ユーティリティ
 * 機能: パス検証と正規化
 */
pub struct PathUtils;

impl PathUtils {
    /**
     * パスが有効なファイルパスか検証
     *
     * # Arguments
     * * `path` - 検証するパス
     *
     * # Returns
     * * `Result<PathBuf, TextTransformError>` - 正規化されたパスまたはエラー
     */
    pub fn validate_file_path<P: AsRef<Path>>(path: P) -> Result<PathBuf, TextTransformError> {
        let path = path.as_ref();

        // パスが空でないか確認
        if path.as_os_str().is_empty() {
            return Err(TextTransformError::PathError("パスが空です".to_string()));
        }

        // 絶対パスに変換（相対パスの場合）
        let absolute_path = if path.is_absolute() {
            path.to_path_buf()
        } else {
            std::env::current_dir()
                .map_err(|e| {
                    TextTransformError::PathError(format!(
                        "カレントディレクトリの取得に失敗: {}",
                        e
                    ))
                })?
                .join(path)
        };

        Ok(absolute_path)
    }

    /**
     * 親ディレクトリが存在するか確認し、必要に応じて作成
     *
     * # Arguments
     * * `path` - ファイルパス
     *
     * # Returns
     * * `Result<(), TextTransformError>` - 成功またはエラー
     */
    pub async fn ensure_parent_dir<P: AsRef<Path>>(path: P) -> Result<(), TextTransformError> {
        let path = path.as_ref();

        if let Some(parent) = path.parent() {
            if !parent.exists() {
                fs::create_dir_all(parent).await.map_err(|e| {
                    TextTransformError::PathError(format!("ディレクトリの作成に失敗: {}", e))
                })?;
            }
        }

        Ok(())
    }

    /**
     * project.yaml を手掛かりにプロジェクトルートを探索
     *
     * # Arguments
     * * `path` - 探索の起点となるパス
     *
     * # Returns
     * * `Option<PathBuf>` - 見つかったプロジェクトルート
     */
    pub fn find_project_root<P: AsRef<Path>>(path: P) -> Option<PathBuf> {
        let mut current = path.as_ref();
        if current.is_file() {
            current = current.parent()?;
        }

        let mut cursor = Some(current.to_path_buf());
        while let Some(dir) = cursor {
            let marker = dir.join("project.yaml");
            if marker.exists() {
                return Some(dir);
            }
            cursor = dir.parent().map(|p| p.to_path_buf());
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[tokio::test]
    async fn test_path_validation() {
        let path = PathUtils::validate_file_path("test.txt").unwrap();
        assert!(path.is_absolute());
    }

    #[test]
    fn test_backup_file_name_generation() {
        let original = Path::new("/tmp/test.txt");
        let name = FileWriter::generate_backup_file_name(original);
        assert!(name.starts_with("test.backup."));
        assert!(name.ends_with(".txt"));
    }

    #[test]
    fn test_find_project_root() {
        let temp = tempdir().unwrap();
        let project_dir = temp.path().join("my_project");
        std::fs::create_dir_all(project_dir.join("src")).unwrap();
        std::fs::write(project_dir.join("project.yaml"), "name: example").unwrap();

        let file_path = project_dir.join("src").join("main.rs");
        let root = PathUtils::find_project_root(&file_path).unwrap();
        assert_eq!(root, project_dir);
    }
}
