/**
 * 機能: テキスト変換の再利用可能なロジック
 * 理由: コンポーネント間で共通のテキスト変換処理を共有
 * 設計思想:
 *   - Composition APIによる状態とロジックのカプセル化
 *   - リアクティブな状態管理
 *   - Result型による安全なエラーハンドリング
 */

import { ref, computed } from 'vue'
import { TextTransformAPI } from '@/api/text-transform'
import { FileAPI } from '@/api/file'
import { useAppStore } from '@/stores/app'
import type {
  TransformStep,
  StepLog,
  TransformStepWithId,
} from '@/types/text-transform'

/**
 * テキスト変換Composable
 * 理由: テキスト変換の状態管理とロジックを提供
 *
 * @returns テキスト変換に必要な状態とアクション
 *
 * @example
 * const {
 *   inputText,
 *   outputText,
 *   steps,
 *   addStep,
 *   executeTransform,
 * } = useTextTransform()
 *
 * // ステップを追加
 * addStep({ type: 'case_convert', mode: 'upper' })
 *
 * // 変換実行
 * await executeTransform()
 */
export function useTextTransform() {
  const appStore = useAppStore()

  // 状態
  const inputText = ref<string>('')
  const outputText = ref<string>('')
  const steps = ref<TransformStepWithId[]>([])
  const stepLogs = ref<StepLog[]>([])
  const processing = ref<boolean>(false)
  const processingTimeMs = ref<number>(0)

  // 計算プロパティ
  const hasSteps = computed(() => steps.value.length > 0)
  const canExecute = computed(() => inputText.value.length > 0 && hasSteps.value)
  const hasOutput = computed(() => outputText.value.length > 0)

  /**
   * IDを生成
   * 理由: 各ステップに一意のIDを付与してVueのkey属性に使用
   */
  function generateStepId(): string {
    return `step_${Date.now()}_${Math.random().toString(36).substring(2, 9)}`
  }

  /**
   * ステップを追加
   * 機能: パイプラインに新しい変換ステップを追加
   *
   * @param step - 追加するステップ
   */
  function addStep(step: TransformStep): void {
    const stepWithId: TransformStepWithId = {
      ...step,
      id: generateStepId(),
      enabled: true,
    }
    steps.value.push(stepWithId)
  }

  /**
   * ステップを削除
   *
   * @param id - 削除するステップのID
   */
  function removeStep(id: string): void {
    const index = steps.value.findIndex((s: TransformStepWithId) => s.id === id)
    if (index !== -1) {
      steps.value.splice(index, 1)
    }
  }

  /**
   * ステップを更新
   *
   * @param id - 更新するステップのID
   * @param step - 新しいステップ定義
   */
  function updateStep(id: string, step: TransformStep): void {
    const index = steps.value.findIndex((s: TransformStepWithId) => s.id === id)
    if (index !== -1) {
      steps.value[index] = {
        ...step,
        id,
        enabled: steps.value[index].enabled,
      }
    }
  }

  /**
   * ステップを並び替え
   *
   * @param fromIndex - 移動元のインデックス
   * @param toIndex - 移動先のインデックス
   */
  function moveStep(fromIndex: number, toIndex: number): void {
    if (fromIndex === toIndex) return
    const step = steps.value[fromIndex]
    steps.value.splice(fromIndex, 1)
    steps.value.splice(toIndex, 0, step)
  }

  /**
   * すべてのステップをクリア
   */
  function clearSteps(): void {
    steps.value = []
    stepLogs.value = []
  }

  /**
   * ファイルから入力テキストを読み込む
   *
   * @param path - ファイルパス
   */
  async function loadInputFromFile(path: string): Promise<void> {
    appStore.setLoading(true)

    const result = await FileAPI.readFile(path)

    if (result.success) {
      inputText.value = result.data.content
      appStore.addNotification({
        type: 'success',
        message: `ファイルを読み込みました: ${path}`,
        duration: 3000,
      })
    } else {
      appStore.addNotification({
        type: 'error',
        message: `ファイル読み込みエラー: ${result.error}`,
        duration: 5000,
      })
    }

    appStore.setLoading(false)
  }

  /**
   * テキスト変換を実行（詳細ログなし）
   * 機能: シンプルなテキスト変換を実行
   * 理由: 高速な変換実行（ログ不要の場合）
   */
  async function executeTransform(): Promise<void> {
    if (!canExecute.value) return

    processing.value = true
    appStore.setLoading(true)

    // 有効なステップのみを抽出
    const enabledSteps = steps.value
      .filter((s: TransformStepWithId) => s.enabled !== false)
      .map((s: TransformStepWithId) => {
        // IDとenabledプロパティを除去
        const { id, enabled, ...step } = s
        return step as TransformStep
      })

    const result = await TextTransformAPI.transformText({
      input: inputText.value,
      steps: enabledSteps,
    })

    if (result.success) {
      outputText.value = result.data.output
      processingTimeMs.value = result.data.processing_time_ms
      appStore.addNotification({
        type: 'success',
        message: `変換完了（${result.data.steps_processed}ステップ、${result.data.processing_time_ms}ms）`,
        duration: 3000,
      })
    } else {
      appStore.addNotification({
        type: 'error',
        message: `変換エラー: ${result.error}`,
        duration: 5000,
      })
    }

    processing.value = false
    appStore.setLoading(false)
  }

  /**
   * プレビュー実行（エラーでも途中結果を表示）
   * 機能: パイプラインをプレビュー実行し、詳細ログを取得
   * 理由: UI上でプレビュー表示するため、エラーでも途中結果を確認できる
   */
  async function previewTransform(): Promise<void> {
    if (!canExecute.value) return

    processing.value = true

    const enabledSteps = steps.value
      .filter((s: TransformStepWithId) => s.enabled !== false)
      .map((s: TransformStepWithId) => {
        const { id, enabled, ...step } = s
        return step as TransformStep
      })

    const result = await TextTransformAPI.previewTransform({
      input: inputText.value,
      pipeline: {
        name: 'プレビュー',
        steps: enabledSteps,
      },
    })

    if (result.success) {
      outputText.value = result.data.output
      stepLogs.value = result.data.step_logs
      processingTimeMs.value = result.data.processing_time_ms

      const failedSteps = result.data.step_logs.filter((log: StepLog) => !log.success)
      if (failedSteps.length > 0) {
        appStore.addNotification({
          type: 'warning',
          message: `プレビュー完了（${failedSteps.length}ステップでエラー）`,
          duration: 5000,
        })
      }
    } else {
      appStore.addNotification({
        type: 'error',
        message: `プレビューエラー: ${result.error}`,
        duration: 5000,
      })
    }

    processing.value = false
  }

  /**
   * 出力テキストをファイルに保存
   *
   * @param path - 保存先パス
   * @param createBackup - バックアップ作成フラグ
   */
  async function saveOutputToFile(path: string, createBackup = true): Promise<void> {
    if (!hasOutput.value) {
      appStore.addNotification({
        type: 'warning',
        message: '保存する出力テキストがありません',
        duration: 3000,
      })
      return
    }

    appStore.setLoading(true)

    const result = await FileAPI.writeFile(path, outputText.value, { createBackup })

    if (result.success) {
      appStore.addNotification({
        type: 'success',
        message: result.data.message,
        duration: 3000,
      })
    } else {
      appStore.addNotification({
        type: 'error',
        message: `保存エラー: ${result.error}`,
        duration: 5000,
      })
    }

    appStore.setLoading(false)
  }

  /**
   * 入力と出力をリセット
   */
  function reset(): void {
    inputText.value = ''
    outputText.value = ''
    stepLogs.value = []
    processingTimeMs.value = 0
  }

  return {
    // 状態
    inputText,
    outputText,
    steps,
    stepLogs,
    processing,
    processingTimeMs,
    // 計算プロパティ
    hasSteps,
    canExecute,
    hasOutput,
    // アクション
    addStep,
    removeStep,
    updateStep,
    moveStep,
    clearSteps,
    loadInputFromFile,
    executeTransform,
    previewTransform,
    saveOutputToFile,
    reset,
  }
}
