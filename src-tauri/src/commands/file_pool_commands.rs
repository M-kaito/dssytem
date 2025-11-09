/**
 * 機能: ファイルプール方式パイプラインのTauriコマンド
 * 理由: フロントエンドからファイルプール操作を可能にする
 * 設計思想:
 *   - Result型で統一的なエラーハンドリング
 *   - プレビュー機能で実行前確認が可能
 */
use crate::core::file_pool_operations::execute_pipeline;
use crate::core::{FilePool, FilePoolStep, PipelineResult, PreviewStepResponse};
use tauri::command;

/**
 * パイプライン実行コマンド
 * 機能: ファイルプール方式のパイプラインを実行
 *
 * @param steps - 実行するステップ群
 * @param initial_pool - 初期ファイルプール（オプション）
 * @returns パイプライン実行結果
 */
#[command]
pub async fn execute_file_pool_pipeline_command(
    steps: Vec<FilePoolStep>,
    initial_pool: Option<FilePool>,
) -> Result<PipelineResult, String> {
    execute_pipeline(steps, initial_pool)
}

/**
 * ステッププレビューコマンド
 * 機能: 単一ステップの実行結果をプレビュー
 *
 * @param file_pool - 現在のファイルプール
 * @param step - プレビューするステップ
 * @returns プレビュー結果
 */
#[command]
pub async fn preview_file_pool_step(
    file_pool: FilePool,
    step: FilePoolStep,
) -> Result<PreviewStepResponse, String> {
    // 単一ステップのパイプラインとして実行
    let result = execute_pipeline(vec![step], Some(file_pool))?;

    // 最初のステップ結果を取得
    let step_result = result
        .step_results
        .first()
        .cloned()
        .ok_or_else(|| "ステップ結果が見つかりません".to_string())?;

    Ok(PreviewStepResponse {
        file_pool: result.file_pool,
        result: step_result,
    })
}

/**
 * ファイル選択ダイアログ表示コマンド
 * 注意: Tauri 2.xではダイアログはフロントエンド側で処理するため、
 * このコマンドは使用しません（プレースホルダー）
 */
#[command]
pub async fn select_files_dialog(_multiple: bool) -> Result<Vec<String>, String> {
    Err(
        "このコマンドは使用されません。フロントエンド側でdialogプラグインを使用してください"
            .to_string(),
    )
}

/**
 * ファイル保存ダイアログ表示コマンド
 * 注意: Tauri 2.xではダイアログはフロントエンド側で処理するため、
 * このコマンドは使用しません（プレースホルダー）
 */
#[command]
pub async fn save_file_dialog(_default_name: Option<String>) -> Result<String, String> {
    Err(
        "このコマンドは使用されません。フロントエンド側でdialogプラグインを使用してください"
            .to_string(),
    )
}

/**
 * ファイルプールから特定のファイル内容を取得
 * 機能: デバッグやプレビューのために使用
 *
 * @param file_pool - ファイルプール
 * @param file_id - 取得するファイルID
 * @returns ファイル内容
 */
#[command]
pub async fn get_file_from_pool(file_pool: FilePool, file_id: String) -> Result<String, String> {
    let file = file_pool.get(&file_id)?;
    Ok(file.content.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{FileEntry, FileSource, ReplaceOutputMode, SplitOutputMode};

    #[tokio::test]
    async fn test_execute_pipeline_split() {
        let mut initial_pool = FilePool::new();
        initial_pool.add(FileEntry {
            id: "file1".to_string(),
            name: "test.txt".to_string(),
            content: "<section>Content 1</section>\n<section>Content 2</section>".to_string(),
            source: FileSource::Loaded {
                path: "test.txt".to_string(),
            },
            created_at: chrono::Utc::now().to_rfc3339(),
        });

        let steps = vec![FilePoolStep::SplitByTag {
            input_file: "file1".to_string(),
            start_tag: "<section>".to_string(),
            end_tag: "</section>".to_string(),
            output_mode: SplitOutputMode::Auto {
                prefix: "sec".to_string(),
            },
        }];

        let result = execute_file_pool_pipeline_command(steps, Some(initial_pool))
            .await
            .unwrap();

        assert_eq!(result.step_results.len(), 1);
        assert!(result.step_results[0].success);
        assert_eq!(result.file_pool.files.len(), 3); // file1 + sec1 + sec2
    }

    #[tokio::test]
    async fn test_execute_pipeline_replace() {
        let mut initial_pool = FilePool::new();
        initial_pool.add(FileEntry {
            id: "file1".to_string(),
            name: "test.txt".to_string(),
            content: "Hello World\nHello Rust".to_string(),
            source: FileSource::Loaded {
                path: "test.txt".to_string(),
            },
            created_at: chrono::Utc::now().to_rfc3339(),
        });

        let steps = vec![FilePoolStep::Replace {
            input_file: "file1".to_string(),
            pattern: "Hello".to_string(),
            replacement: "Hi".to_string(),
            is_regex: false,
            multiline: false,
            output_mode: ReplaceOutputMode::InPlace,
        }];

        let result = execute_file_pool_pipeline_command(steps, Some(initial_pool))
            .await
            .unwrap();

        assert!(result.step_results[0].success);
        assert!(result.step_results[0].changes_summary.contains("2"));

        let file1 = result.file_pool.get("file1").unwrap();
        assert!(file1.content.contains("Hi"));
        assert!(!file1.content.contains("Hello"));
    }
}
