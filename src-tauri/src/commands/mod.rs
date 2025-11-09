/**
 * 機能: Tauriコマンド群のモジュール
 * 理由: フロントエンドから呼び出されるすべてのコマンドを集約
 */
pub mod file_commands;
pub mod file_pool_commands;
pub mod fs;
pub mod section_merger_commands;
pub mod text_transform_commands;

// 再エクスポート: lib.rsから簡単にアクセスできるようにする
pub use file_commands::{file_exists, read_file, read_multiple_files, write_file};
pub use text_transform_commands::{
    load_pipeline, preview_text_transform, run_pipeline, save_pipeline, transform_text,
};

// ファイルプール方式コマンドの再エクスポート
pub use file_pool_commands::{
    execute_file_pool_pipeline_command, get_file_from_pool, preview_file_pool_step,
    save_file_dialog, select_files_dialog,
};
pub use section_merger_commands::run_section_merger_command;

// ファイルシステム操作コマンド
pub use fs::{
    create_directory_entry, create_file_entry, delete_entry, import_entries, move_entry,
    read_directory_children, read_directory_tree, rename_entry,
};
