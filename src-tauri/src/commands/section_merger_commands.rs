/**
 * 機能: SectionMerger向けTauriコマンド
 * 理由: フロントエンドからセクション統合処理を呼び出す入口を提供
 */
use crate::core::{run_section_merger, MergeResult, SectionMergerRequest};

/**
 * 【Tauriコマンド】セクション統合を実行
 *
 * @param request - 入力ファイル・抽出設定
 * @returns セクション統合結果
 */
#[tauri::command]
pub async fn run_section_merger_command(
    request: SectionMergerRequest,
) -> Result<MergeResult, String> {
    run_section_merger(request)
        .await
        .map_err(|e| e.to_frontend_message())
}
