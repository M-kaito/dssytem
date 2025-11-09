/**
 * 機能: ユーティリティモジュール
 * 理由: エラー型とファイルI/Oユーティリティを提供
 */
pub mod error;
pub mod file_io;

// 再エクスポート: 他のモジュールから簡単にアクセスできるようにする
pub use error::TextTransformError;
