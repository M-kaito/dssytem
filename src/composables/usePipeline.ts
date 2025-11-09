/**
 * 機能: パイプライン管理の再利用可能なロジック
 * 理由: パイプラインの保存/読み込み/管理を共通化
 * 設計思想:
 *   - パイプラインのライフサイクル管理
 *   - ローカルストレージへの自動保存
 *   - Result型による安全なファイル操作
 */

import { ref, computed } from 'vue'
import { TextTransformAPI } from '@/api/text-transform'
import { useAppStore } from '@/stores/app'
import type {
  TransformPipeline,
  TransformStep,
  TransformStepWithId,
} from '@/types/text-transform'

/**
 * パイプライン管理Composable
 * 理由: パイプラインの保存/読み込み/履歴管理を提供
 *
 * @returns パイプライン管理に必要な状態とアクション
 *
 * @example
 * const {
 *   currentPipeline,
 *   recentPipelines,
 *   savePipeline,
 *   loadPipeline,
 * } = usePipeline()
 *
 * // パイプラインを保存
 * await savePipeline(pipeline, '/path/to/pipeline.json')
 *
 * // パイプラインを読み込み
 * const pipeline = await loadPipeline('/path/to/pipeline.json')
 */
export function usePipeline() {
  const appStore = useAppStore()

  // 状態
  const currentPipeline = ref<TransformPipeline | null>(null)
  const recentPipelines = ref<TransformPipeline[]>([])
  const loading = ref<boolean>(false)

  // LocalStorageキー
  const RECENT_PIPELINES_KEY = 'text_transform_recent_pipelines'
  const MAX_RECENT_PIPELINES = 10

  // 計算プロパティ
  const hasCurrentPipeline = computed(() => currentPipeline.value !== null)
  const hasRecentPipelines = computed(() => recentPipelines.value.length > 0)

  /**
   * 最近使用したパイプラインをロード
   * 理由: アプリ起動時に履歴を復元
   */
  function loadRecentPipelines(): void {
    try {
      const stored = localStorage.getItem(RECENT_PIPELINES_KEY)
      if (stored) {
        recentPipelines.value = JSON.parse(stored)
      }
    } catch (error) {
      console.error('Failed to load recent pipelines:', error)
    }
  }

  /**
   * 最近使用したパイプラインを保存
   * 理由: 履歴を永続化
   */
  function saveRecentPipelines(): void {
    try {
      localStorage.setItem(RECENT_PIPELINES_KEY, JSON.stringify(recentPipelines.value))
    } catch (error) {
      console.error('Failed to save recent pipelines:', error)
    }
  }

  /**
   * パイプラインを履歴に追加
   *
   * @param pipeline - 追加するパイプライン
   */
  function addToRecentPipelines(pipeline: TransformPipeline): void {
    // 同名のパイプラインがあれば削除
    const index = recentPipelines.value.findIndex((p: TransformPipeline) => p.name === pipeline.name)
    if (index !== -1) {
      recentPipelines.value.splice(index, 1)
    }

    // 先頭に追加
    recentPipelines.value.unshift(pipeline)

    // 最大数を超えたら古いものを削除
    if (recentPipelines.value.length > MAX_RECENT_PIPELINES) {
      recentPipelines.value = recentPipelines.value.slice(0, MAX_RECENT_PIPELINES)
    }

    saveRecentPipelines()
  }

  /**
   * ステップからパイプラインを作成
   * 機能: TransformStepWithId配列からTransformPipeline型を生成
   *
   * @param name - パイプライン名
   * @param steps - ステップ配列
   * @param description - 説明（オプション）
   * @returns パイプライン
   */
  function createPipeline(
    name: string,
    steps: TransformStepWithId[],
    description?: string
  ): TransformPipeline {
    // IDとenabledプロパティを除去
    const cleanSteps: TransformStep[] = steps.map((s) => {
      const { id, enabled, ...step } = s
      return step as TransformStep
    })

    return {
      name,
      description,
      steps: cleanSteps,
      created_at: new Date().toISOString(),
    }
  }

  /**
   * パイプラインをファイルに保存
   * 機能: パイプライン定義をJSON形式で保存
   *
   * @param pipeline - 保存するパイプライン
   * @param path - 保存先パス
   */
  async function savePipeline(pipeline: TransformPipeline, path: string): Promise<boolean> {
    loading.value = true
    appStore.setLoading(true)

    const result = await TextTransformAPI.savePipeline({ pipeline, path })

    if (result.success) {
      currentPipeline.value = pipeline
      addToRecentPipelines(pipeline)
      appStore.addNotification({
        type: 'success',
        message: `パイプラインを保存しました: ${path}`,
        duration: 3000,
      })
    } else {
      appStore.addNotification({
        type: 'error',
        message: `保存エラー: ${result.error}`,
        duration: 5000,
      })
    }

    loading.value = false
    appStore.setLoading(false)

    return result.success
  }

  /**
   * パイプラインをファイルから読み込み
   * 機能: JSON形式のパイプライン定義ファイルを読み込む
   *
   * @param path - 読み込み元パス
   * @returns 読み込んだパイプライン（失敗時はnull）
   */
  async function loadPipeline(path: string): Promise<TransformPipeline | null> {
    loading.value = true
    appStore.setLoading(true)

    const result = await TextTransformAPI.loadPipeline({ path })

    if (result.success) {
      const pipeline = result.data.pipeline
      currentPipeline.value = pipeline
      addToRecentPipelines(pipeline)
      appStore.addNotification({
        type: 'success',
        message: `パイプラインを読み込みました: ${pipeline.name}`,
        duration: 3000,
      })
      loading.value = false
      appStore.setLoading(false)
      return pipeline
    } else {
      appStore.addNotification({
        type: 'error',
        message: `読み込みエラー: ${result.error}`,
        duration: 5000,
      })
      loading.value = false
      appStore.setLoading(false)
      return null
    }
  }

  /**
   * 履歴からパイプラインを選択
   *
   * @param pipeline - 選択するパイプライン
   */
  function selectPipeline(pipeline: TransformPipeline): void {
    currentPipeline.value = pipeline
  }

  /**
   * 現在のパイプラインをクリア
   */
  function clearCurrentPipeline(): void {
    currentPipeline.value = null
  }

  /**
   * 履歴からパイプラインを削除
   *
   * @param name - 削除するパイプライン名
   */
  function removeFromRecentPipelines(name: string): void {
    const index = recentPipelines.value.findIndex((p: TransformPipeline) => p.name === name)
    if (index !== -1) {
      recentPipelines.value.splice(index, 1)
      saveRecentPipelines()
    }
  }

  /**
   * すべての履歴をクリア
   */
  function clearRecentPipelines(): void {
    recentPipelines.value = []
    localStorage.removeItem(RECENT_PIPELINES_KEY)
  }

  // 初期化時に履歴を読み込む
  loadRecentPipelines()

  return {
    // 状態
    currentPipeline,
    recentPipelines,
    loading,
    // 計算プロパティ
    hasCurrentPipeline,
    hasRecentPipelines,
    // アクション
    createPipeline,
    savePipeline,
    loadPipeline,
    selectPipeline,
    clearCurrentPipeline,
    removeFromRecentPipelines,
    clearRecentPipelines,
  }
}
