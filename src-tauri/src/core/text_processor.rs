/**
 * 機能: テキスト変換パイプライン実行エンジン
 * 理由: 複数の変換ステップを順序通りに実行し、詳細なログを提供
 * 設計思想:
 *   - ステップごとの実行時間計測
 *   - エラー発生時はどのステップで失敗したかを明確化
 *   - 中間結果のトラッキング（デバッグ用）
 */
use crate::core::transformers::apply_transform;
use crate::core::types::{RunPipelineResponse, StepLog, TransformStep, TransformTextResponse};
use crate::utils::TextTransformError;
use std::time::Instant;

/**
 * テキスト変換パイプライン実行
 * 理由: 複数の変換ステップを連続して実行
 *
 * # Arguments
 * * `input` - 入力テキスト
 * * `steps` - 変換ステップのリスト
 *
 * # Returns
 * * `Result<TransformTextResponse, TextTransformError>` - 変換結果またはエラー
 *
 * # Examples
 * ```
 * let steps = vec![
 *     TransformStep::Trim { mode: TrimMode::Both },
 *     TransformStep::RemoveEmptyLines,
 * ];
 * let response = execute_pipeline("  hello\n\nworld  ".to_string(), steps)?;
 * assert_eq!(response.output, "hello\nworld");
 * ```
 */
pub fn execute_pipeline(
    input: String,
    steps: Vec<TransformStep>,
) -> Result<TransformTextResponse, TextTransformError> {
    let start_time = Instant::now();
    let mut text = input;
    let mut steps_processed = 0;

    // 各ステップを順番に実行
    for (index, step) in steps.iter().enumerate() {
        text = apply_transform(text, step).map_err(|e| TextTransformError::PipelineStepError {
            step: index + 1,
            message: e.to_string(),
        })?;

        steps_processed += 1;
    }

    let processing_time_ms = start_time.elapsed().as_millis();

    Ok(TransformTextResponse {
        output: text,
        steps_processed,
        processing_time_ms,
    })
}

/**
 * 詳細ログ付きパイプライン実行
 * 理由: 各ステップの実行結果とエラーを詳細に記録
 *
 * # Arguments
 * * `input` - 入力テキスト
 * * `steps` - 変換ステップのリスト
 * * `pipeline_name` - パイプライン名
 *
 * # Returns
 * * `Result<RunPipelineResponse, TextTransformError>` - 詳細な実行結果
 */
pub fn execute_pipeline_with_logs(
    input: String,
    steps: Vec<TransformStep>,
    pipeline_name: String,
) -> Result<RunPipelineResponse, TextTransformError> {
    let start_time = Instant::now();
    let mut text = input;
    let mut step_logs = Vec::new();
    let mut steps_processed = 0;

    // 各ステップを実行し、ログを記録
    for (index, step) in steps.iter().enumerate() {
        let step_start = Instant::now();
        let step_name = get_step_name(step);

        match apply_transform(text.clone(), step) {
            Ok(result) => {
                text = result;
                steps_processed += 1;

                let log = StepLog {
                    step_number: index,
                    step_name,
                    success: true,
                    message: Some("成功".to_string()),
                    processing_time_ms: step_start.elapsed().as_millis(),
                };
                step_logs.push(log);
            }
            Err(e) => {
                // エラーが発生した場合もログに記録し、処理を中断
                let log = StepLog {
                    step_number: index,
                    step_name,
                    success: false,
                    message: Some(e.to_string()),
                    processing_time_ms: step_start.elapsed().as_millis(),
                };
                step_logs.push(log);

                // エラーで中断
                return Err(TextTransformError::PipelineStepError {
                    step: index + 1,
                    message: e.to_string(),
                });
            }
        }
    }

    let processing_time_ms = start_time.elapsed().as_millis();

    Ok(RunPipelineResponse {
        output: text,
        pipeline_name,
        steps_processed,
        processing_time_ms,
        step_logs,
    })
}

/**
 * ステップ名を取得
 * 理由: ログに表示するための人間が読みやすいステップ名
 */
fn get_step_name(step: &TransformStep) -> String {
    match step {
        TransformStep::RegexReplace { pattern, .. } => {
            format!("正規表現置換: {}", pattern)
        }
        TransformStep::CaseConvert { mode } => {
            format!("大文字小文字変換: {:?}", mode)
        }
        TransformStep::LineFilter { pattern, .. } => {
            format!("行フィルタリング: {}", pattern)
        }
        TransformStep::AddLineNumbers { .. } => "行番号追加".to_string(),
        TransformStep::Trim { mode } => {
            format!("トリム: {:?}", mode)
        }
        TransformStep::Join { .. } => "結合".to_string(),
        TransformStep::RemoveEmptyLines => "空行削除".to_string(),
        TransformStep::SortLines { .. } => "行の並び替え".to_string(),
        TransformStep::RemoveDuplicateLines { .. } => "重複行削除".to_string(),
        TransformStep::AddPrefix { prefix, .. } => {
            format!("プレフィックス追加: {}", prefix)
        }
        TransformStep::AddSuffix { suffix, .. } => {
            format!("サフィックス追加: {}", suffix)
        }
    }
}

/**
 * プレビュー実行（エラーが発生しても処理を継続）
 * 理由: UI上でプレビュー表示するため、エラーでも途中結果を返す
 *
 * # Arguments
 * * `input` - 入力テキスト
 * * `steps` - 変換ステップのリスト
 *
 * # Returns
 * * `RunPipelineResponse` - エラーがあっても途中結果を含むレスポンス
 */
pub fn preview_pipeline(input: String, steps: Vec<TransformStep>) -> RunPipelineResponse {
    let start_time = Instant::now();
    let mut text = input;
    let mut step_logs = Vec::new();
    let mut steps_processed = 0;

    for (index, step) in steps.iter().enumerate() {
        let step_start = Instant::now();
        let step_name = get_step_name(step);

        match apply_transform(text.clone(), step) {
            Ok(result) => {
                text = result;
                steps_processed += 1;

                let log = StepLog {
                    step_number: index,
                    step_name,
                    success: true,
                    message: Some("成功".to_string()),
                    processing_time_ms: step_start.elapsed().as_millis(),
                };
                step_logs.push(log);
            }
            Err(e) => {
                // エラーが発生しても処理を継続（プレビュー用）
                let log = StepLog {
                    step_number: index,
                    step_name,
                    success: false,
                    message: Some(e.to_string()),
                    processing_time_ms: step_start.elapsed().as_millis(),
                };
                step_logs.push(log);

                // エラー発生後は以降のステップをスキップ
                break;
            }
        }
    }

    let processing_time_ms = start_time.elapsed().as_millis();

    RunPipelineResponse {
        output: text,
        pipeline_name: "プレビュー".to_string(),
        steps_processed,
        processing_time_ms,
        step_logs,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::types::{CaseMode, TrimMode};

    #[test]
    fn test_execute_pipeline() {
        let steps = vec![
            TransformStep::Trim {
                mode: TrimMode::Both,
            },
            TransformStep::CaseConvert {
                mode: CaseMode::Upper,
            },
        ];

        let result = execute_pipeline("  hello world  ".to_string(), steps).unwrap();

        assert_eq!(result.output, "HELLO WORLD");
        assert_eq!(result.steps_processed, 2);
    }

    #[test]
    fn test_execute_pipeline_with_error() {
        let steps = vec![
            TransformStep::Trim {
                mode: TrimMode::Both,
            },
            TransformStep::RegexReplace {
                pattern: "[invalid".to_string(), // 無効な正規表現
                replacement: "X".to_string(),
                case_insensitive: false,
                multiline: false,
            },
        ];

        let result = execute_pipeline("  hello  ".to_string(), steps);

        assert!(result.is_err());
    }

    #[test]
    fn test_preview_pipeline_with_error() {
        let steps = vec![
            TransformStep::Trim {
                mode: TrimMode::Both,
            },
            TransformStep::RegexReplace {
                pattern: "[invalid".to_string(),
                replacement: "X".to_string(),
                case_insensitive: false,
                multiline: false,
            },
            TransformStep::CaseConvert {
                mode: CaseMode::Upper,
            },
        ];

        let result = preview_pipeline("  hello  ".to_string(), steps);

        // プレビューはエラーでも結果を返す
        assert_eq!(result.output, "hello"); // 最初のTrimまで実行
        assert_eq!(result.steps_processed, 1);
        assert_eq!(result.step_logs.len(), 2); // Trimとエラーステップ
        assert!(!result.step_logs[1].success);
    }

    #[test]
    fn test_get_step_name() {
        let step = TransformStep::RegexReplace {
            pattern: r"\d+".to_string(),
            replacement: "X".to_string(),
            case_insensitive: false,
            multiline: false,
        };

        let name = get_step_name(&step);
        assert!(name.contains("正規表現置換"));
        assert!(name.contains(r"\d+"));
    }
}
