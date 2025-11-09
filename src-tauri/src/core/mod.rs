/**
 * 機能: コアビジネスロジックモジュール
 * 理由: テキスト変換処理のビジネスロジックを集約
 */
pub mod text_processor;
pub mod transformers;
pub mod types;

// ファイルプール方式のパイプライン処理
pub mod file_pool;
pub mod file_pool_operations;
pub mod section_merger;

// 再エクスポート: lib.rsから簡単にアクセスできるようにする
pub use text_processor::{execute_pipeline, execute_pipeline_with_logs, preview_pipeline};
pub use types::*;

// ファイルプール方式の再エクスポート
pub use file_pool::*;
#[allow(unused_imports)]
pub use file_pool_operations::*;
pub use section_merger::*;
