/**
 * 機能: テキスト変換に関するTauriコマンド
 * 理由: フロントエンドからテキスト変換処理を呼び出す
 * 設計思想:
 *   - フロントエンドとバックエンドのインターフェース層
 *   - ビジネスロジックはcore/に委譲
 *   - 戻り値はResult<T, String>（Tauriの要件）
 */
use crate::core::{
    execute_pipeline, execute_pipeline_with_logs, preview_pipeline, LoadPipelineRequest,
    LoadPipelineResponse, RunPipelineRequest, RunPipelineResponse, SavePipelineRequest,
    SavePipelineResponse, TransformPipeline, TransformTextRequest, TransformTextResponse,
};
use crate::utils::file_io::{FileReader, FileWriter};

/**
 * 【Tauriコマンド】テキスト変換を実行
 *
 * # Arguments
 * * `request` - 変換リクエスト
 *
 * # Returns
 * * `Result<TransformTextResponse, String>` - 変換結果またはエラー
 *
 * # フロントエンドからの呼び出し例
 * ```typescript
 * const response = await invoke<TransformTextResponse>('transform_text', {
 *   request: {
 *     input: 'hello world',
 *     steps: [
 *       { type: 'case_convert', mode: 'upper' },
 *       { type: 'trim', mode: 'both' }
 *     ]
 *   }
 * });
 * console.log(response.output); // "HELLO WORLD"
 * ```
 */
#[tauri::command]
pub async fn transform_text(
    request: TransformTextRequest,
) -> Result<TransformTextResponse, String> {
    execute_pipeline(request.input, request.steps).map_err(|e| e.to_frontend_message())
}

/**
 * 【Tauriコマンド】パイプラインを実行（詳細ログ付き）
 *
 * # Arguments
 * * `request` - パイプライン実行リクエスト
 *
 * # Returns
 * * `Result<RunPipelineResponse, String>` - 詳細な実行結果
 *
 * # フロントエンドからの呼び出し例
 * ```typescript
 * const response = await invoke<RunPipelineResponse>('run_pipeline', {
 *   request: {
 *     input: 'sample text',
 *     pipeline: {
 *       name: 'My Pipeline',
 *       description: 'テストパイプライン',
 *       steps: [...]
 *     }
 *   }
 * });
 * console.log(response.step_logs); // 各ステップの実行ログ
 * ```
 */
#[tauri::command]
pub async fn run_pipeline(request: RunPipelineRequest) -> Result<RunPipelineResponse, String> {
    execute_pipeline_with_logs(request.input, request.pipeline.steps, request.pipeline.name)
        .map_err(|e| e.to_frontend_message())
}

/**
 * 【Tauriコマンド】パイプラインをプレビュー実行
 * エラーが発生しても途中結果を返す
 *
 * # Arguments
 * * `request` - パイプライン実行リクエスト
 *
 * # Returns
 * * `Result<RunPipelineResponse, String>` - プレビュー結果（常に成功）
 *
 * # 注意
 * プレビュー用のため、エラーが発生しても途中結果を返す
 */
#[tauri::command]
pub async fn preview_text_transform(
    request: RunPipelineRequest,
) -> Result<RunPipelineResponse, String> {
    let result = preview_pipeline(request.input, request.pipeline.steps);
    Ok(result)
}

/**
 * 【Tauriコマンド】パイプラインを保存
 *
 * # Arguments
 * * `request` - パイプライン保存リクエスト
 *
 * # Returns
 * * `Result<SavePipelineResponse, String>` - 保存結果
 *
 * # フロントエンドからの呼び出し例
 * ```typescript
 * const response = await invoke<SavePipelineResponse>('save_pipeline', {
 *   request: {
 *     pipeline: { name: 'My Pipeline', steps: [...] },
 *     path: '/path/to/pipeline.json'
 *   }
 * });
 * console.log(response.message);
 * ```
 */
#[tauri::command]
pub async fn save_pipeline(request: SavePipelineRequest) -> Result<SavePipelineResponse, String> {
    // パイプラインをJSON形式でシリアライズ
    let json = serde_json::to_string_pretty(&request.pipeline)
        .map_err(|e| format!("JSONシリアライズエラー: {}", e))?;

    // ファイルに保存
    FileWriter::write_text(&request.path, &json, false)
        .await
        .map_err(|e| e.to_frontend_message())?;

    Ok(SavePipelineResponse {
        path: request.path,
        message: "パイプラインを保存しました".to_string(),
    })
}

/**
 * 【Tauriコマンド】パイプラインを読み込み
 *
 * # Arguments
 * * `request` - パイプライン読み込みリクエスト
 *
 * # Returns
 * * `Result<LoadPipelineResponse, String>` - 読み込んだパイプライン
 *
 * # フロントエンドからの呼び出し例
 * ```typescript
 * const response = await invoke<LoadPipelineResponse>('load_pipeline', {
 *   request: { path: '/path/to/pipeline.json' }
 * });
 * console.log(response.pipeline.name);
 * ```
 */
#[tauri::command]
pub async fn load_pipeline(request: LoadPipelineRequest) -> Result<LoadPipelineResponse, String> {
    // ファイル読み込み
    let json = FileReader::read_text(&request.path)
        .await
        .map_err(|e| e.to_frontend_message())?;

    // JSONデシリアライズ
    let pipeline: TransformPipeline = serde_json::from_str(&json)
        .map_err(|e| format!("JSON解析エラー: {} (ファイル: {})", e, request.path))?;

    Ok(LoadPipelineResponse { pipeline })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::types::{CaseMode, TransformStep, TrimMode};

    #[tokio::test]
    async fn test_transform_text() {
        let request = TransformTextRequest {
            input: "  hello world  ".to_string(),
            steps: vec![
                TransformStep::Trim {
                    mode: TrimMode::Both,
                },
                TransformStep::CaseConvert {
                    mode: CaseMode::Upper,
                },
            ],
        };

        let result = transform_text(request).await.unwrap();
        assert_eq!(result.output, "HELLO WORLD");
        assert_eq!(result.steps_processed, 2);
    }
}
