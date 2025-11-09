/**
 * 機能: Tauriアプリケーションのメインライブラリ
 * 理由: テキスト加工モジュールのバックエンドエントリーポイント
 * 設計思想:
 *   - モジュール構造による明確な責任分離
 *   - commands: Tauriコマンド層（フロントエンドとのインターフェース）
 *   - core: ビジネスロジック層（テキスト変換処理）
 *   - utils: ユーティリティ層（エラー処理、ファイルI/O）
 */
// モジュール宣言
mod commands;
mod core;
mod diff;
mod pipeline;
mod recorder;
mod utils;

pub use pipeline::run_project_pipeline;
pub use recorder::{
    generate_pipeline_yaml, record_step, PipelineArtifactRef, PipelineStepMeta, RecordedStep,
    StepInputMeta,
};

// Tauriコマンドをインポート
use commands::{
    // ファイルシステム
    create_directory_entry,
    create_file_entry,
    delete_entry,
    // ファイルプール方式パイプライン
    execute_file_pool_pipeline_command,
    // ファイル操作
    file_exists,
    get_file_from_pool,
    import_entries,
    // テキスト変換（既存）
    load_pipeline,
    move_entry,
    preview_file_pool_step,
    preview_text_transform,
    read_directory_children,
    read_directory_tree,
    read_file,
    read_multiple_files,
    rename_entry,
    run_pipeline,
    run_section_merger_command,
    save_file_dialog,
    save_pipeline,
    select_files_dialog,
    transform_text,
    write_file,
};
use diff::diff_output;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            // 既存のコマンド
            greet,
            // ファイル操作コマンド
            read_file,
            read_multiple_files,
            write_file,
            file_exists,
            read_directory_tree,
            read_directory_children,
            create_file_entry,
            create_directory_entry,
            delete_entry,
            rename_entry,
            move_entry,
            import_entries,
            // テキスト変換コマンド（既存）
            transform_text,
            run_pipeline,
            preview_text_transform,
            save_pipeline,
            load_pipeline,
            // ファイルプール方式パイプラインコマンド
            execute_file_pool_pipeline_command,
            preview_file_pool_step,
            select_files_dialog,
            save_file_dialog,
            get_file_from_pool,
            // プロジェクトパイプライン
            record_step,
            generate_pipeline_yaml,
            run_project_pipeline,
            diff_output,
            run_section_merger_command,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
