/**
 * 機能: ファイルプール方式パイプラインのAPI wrapper
 * 理由: Tauriコマンドを型安全に呼び出す
 * 設計思想:
 *   - Result型による統一的なエラーハンドリング
 *   - TypeScriptの型安全性を活用
 */

import { invoke } from '@tauri-apps/api/core'
import type {
  FilePool,
  FilePoolStep,
  PipelineResult,
  PreviewStepResponse,
} from '@/types/file-pool'
import type { Result } from '@/types/common'

/**
 * パイプライン実行API
 * 機能: ファイルプール方式のパイプラインを実行
 *
 * @param steps - 実行するステップ群
 * @param initialPool - 初期ファイルプール（オプション）
 * @returns パイプライン実行結果
 *
 * @example
 * const result = await FilePoolAPI.executePipeline([
 *   {
 *     type: 'split_by_tag',
 *     input_file: 'file1',
 *     start_tag: '<section>',
 *     end_tag: '</section>',
 *     output_mode: { mode: 'auto', prefix: 'sec' }
 *   }
 * ])
 */
export const FilePoolAPI = {
  /**
   * パイプライン実行
   */
  async executePipeline(
    steps: FilePoolStep[],
    initialPool?: FilePool
  ): Promise<Result<PipelineResult, string>> {
    try {
      const result = await invoke<PipelineResult>('execute_file_pool_pipeline_command', {
        steps,
        initialPool: initialPool || null,
      })
      return { success: true, data: result }
    } catch (error) {
      return {
        success: false,
        error: error instanceof Error ? error.message : String(error),
      }
    }
  },

  /**
   * ステッププレビュー
   * 機能: 単一ステップの実行結果をプレビュー
   *
   * @param filePool - 現在のファイルプール
   * @param step - プレビューするステップ
   * @returns プレビュー結果
   *
   * @example
   * const preview = await FilePoolAPI.previewStep(currentPool, {
   *   type: 'replace',
   *   input_file: 'file1',
   *   pattern: 'Hello',
   *   replacement: 'Hi',
   *   output_mode: { mode: 'in_place' }
   * })
   */
  async previewStep(
    filePool: FilePool,
    step: FilePoolStep
  ): Promise<Result<PreviewStepResponse, string>> {
    try {
      const result = await invoke<PreviewStepResponse>('preview_file_pool_step', {
        filePool,
        step,
      })
      return { success: true, data: result }
    } catch (error) {
      return {
        success: false,
        error: error instanceof Error ? error.message : String(error),
      }
    }
  },

  /**
   * ファイルプールから特定ファイルの内容を取得
   *
   * @param filePool - ファイルプール
   * @param fileId - 取得するファイルID
   * @returns ファイル内容
   */
  async getFileFromPool(
    filePool: FilePool,
    fileId: string
  ): Promise<Result<string, string>> {
    try {
      const content = await invoke<string>('get_file_from_pool', {
        filePool,
        fileId,
      })
      return { success: true, data: content }
    } catch (error) {
      return {
        success: false,
        error: error instanceof Error ? error.message : String(error),
      }
    }
  },
}
