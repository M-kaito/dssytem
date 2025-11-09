/**
 * SectionMerger APIラッパー
 *
 * 機能: Rustのセクション統合コマンド(run_section_merger_command)を型安全に呼び出す
 * 理由: パイプラインやユーティリティから共通メソッドで利用できるようにする
 */

import { invoke } from '@tauri-apps/api/core'
import type { Result } from '@/types/common'
import type {
  SectionMergeResult,
  SectionMergerRequest,
} from '@/types/section-merger'

export const SectionMergerAPI = {
  async merge(request: SectionMergerRequest): Promise<Result<SectionMergeResult, string>> {
    try {
      const response = await invoke<SectionMergeResult>('run_section_merger_command', {
        request,
      })
      return { success: true, data: response }
    } catch (error) {
      return {
        success: false,
        error: error instanceof Error ? error.message : String(error),
      }
    }
  },
}
