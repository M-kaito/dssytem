/**
 * 機能: テキスト変換APIラッパー
 * 理由: Tauriコマンドを型安全に呼び出し、Result型でエラーハンドリングを統一
 * 設計思想:
 *   - すべてのAPIはResult型を返す
 *   - エラー時も型安全にハンドリング
 *   - TypeScriptの型推論を最大限活用
 */

import { invoke } from '@tauri-apps/api/core'
import type { Result } from '@/types/common'
import type {
  TransformTextRequest,
  TransformTextResponse,
  RunPipelineRequest,
  RunPipelineResponse,
  SavePipelineRequest,
  SavePipelineResponse,
  LoadPipelineRequest,
  LoadPipelineResponse,
} from '@/types/text-transform'

/**
 * テキスト変換API
 * 理由: Rustバックエンドの機能をフロントエンドから呼び出す
 */
export const TextTransformAPI = {
  /**
   * テキスト変換を実行
   * 機能: 入力テキストに複数のステップを適用して変換
   *
   * @param request - 変換リクエスト（input, steps）
   * @returns 変換結果またはエラー
   *
   * @example
   * const result = await TextTransformAPI.transformText({
   *   input: 'hello world',
   *   steps: [
   *     { type: 'case_convert', mode: 'upper' },
   *     { type: 'trim', mode: 'both' }
   *   ]
   * })
   *
   * if (result.success) {
   *   console.log(result.data.output) // "HELLO WORLD"
   * }
   */
  async transformText(
    request: TransformTextRequest
  ): Promise<Result<TransformTextResponse, string>> {
    try {
      const response = await invoke<TransformTextResponse>('transform_text', { request })
      return { success: true, data: response }
    } catch (error) {
      return { success: false, error: String(error) }
    }
  },

  /**
   * パイプラインを実行（詳細ログ付き）
   * 機能: パイプライン定義に従ってテキスト変換を実行し、各ステップのログを取得
   *
   * @param request - パイプライン実行リクエスト
   * @returns 詳細な実行結果（ステップごとのログ含む）
   *
   * @example
   * const result = await TextTransformAPI.runPipeline({
   *   input: 'test',
   *   pipeline: {
   *     name: 'My Pipeline',
   *     steps: [...]
   *   }
   * })
   *
   * if (result.success) {
   *   console.log(result.data.step_logs) // 各ステップのログ
   * }
   */
  async runPipeline(
    request: RunPipelineRequest
  ): Promise<Result<RunPipelineResponse, string>> {
    try {
      const response = await invoke<RunPipelineResponse>('run_pipeline', { request })
      return { success: true, data: response }
    } catch (error) {
      return { success: false, error: String(error) }
    }
  },

  /**
   * プレビュー実行
   * 機能: パイプラインをプレビュー実行（エラーが発生しても途中結果を返す）
   * 理由: UI上でプレビュー表示するため、エラーでも途中結果を確認できる
   *
   * @param request - パイプライン実行リクエスト
   * @returns プレビュー結果（常に成功、エラー時も途中結果を含む）
   *
   * @example
   * const result = await TextTransformAPI.previewTransform({
   *   input: 'test',
   *   pipeline: { name: 'Test', steps: [...] }
   * })
   *
   * // エラーが発生しても result.success === true
   * if (result.success) {
   *   const failedSteps = result.data.step_logs.filter(log => !log.success)
   *   console.log('Failed steps:', failedSteps)
   * }
   */
  async previewTransform(
    request: RunPipelineRequest
  ): Promise<Result<RunPipelineResponse, string>> {
    try {
      const response = await invoke<RunPipelineResponse>('preview_text_transform', { request })
      return { success: true, data: response }
    } catch (error) {
      return { success: false, error: String(error) }
    }
  },

  /**
   * パイプラインを保存
   * 機能: パイプライン定義をJSON形式でファイルに保存
   *
   * @param request - 保存リクエスト（pipeline, path）
   * @returns 保存結果
   *
   * @example
   * const result = await TextTransformAPI.savePipeline({
   *   pipeline: {
   *     name: 'My Pipeline',
   *     steps: [...]
   *   },
   *   path: '/path/to/pipeline.json'
   * })
   *
   * if (result.success) {
   *   console.log(result.data.message) // "パイプラインを保存しました"
   * }
   */
  async savePipeline(
    request: SavePipelineRequest
  ): Promise<Result<SavePipelineResponse, string>> {
    try {
      const response = await invoke<SavePipelineResponse>('save_pipeline', { request })
      return { success: true, data: response }
    } catch (error) {
      return { success: false, error: String(error) }
    }
  },

  /**
   * パイプラインを読み込み
   * 機能: JSON形式のパイプライン定義ファイルを読み込む
   *
   * @param request - 読み込みリクエスト（path）
   * @returns パイプライン定義
   *
   * @example
   * const result = await TextTransformAPI.loadPipeline({
   *   path: '/path/to/pipeline.json'
   * })
   *
   * if (result.success) {
   *   const pipeline = result.data.pipeline
   *   console.log(pipeline.name, pipeline.steps.length)
   * }
   */
  async loadPipeline(
    request: LoadPipelineRequest
  ): Promise<Result<LoadPipelineResponse, string>> {
    try {
      const response = await invoke<LoadPipelineResponse>('load_pipeline', { request })
      return { success: true, data: response }
    } catch (error) {
      return { success: false, error: String(error) }
    }
  },
}
