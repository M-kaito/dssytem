/**
 * 機能: ファイルプールパイプライン実行のComposable
 * 理由: パイプライン実行ロジックの再利用
 * 設計思想:
 *   - ステップ管理とパイプライン実行
 *   - プレビュー機能の提供
 *   - 実行履歴の管理
 */

import { ref, computed } from 'vue'
import { FilePoolAPI } from '@/api/file-pool'
import { useAppStore } from '@/stores/app'
import type {
  FilePoolStep,
  StepResult,
  FilePool,
  PipelineExecutionState,
  FilePoolSnapshot,
} from '@/types/file-pool'

/**
 * UI表示用のステップ（ID付き）
 */
export type FilePoolStepWithId = FilePoolStep & {
  id: string
  enabled?: boolean
}

/**
 * ファイルプールパイプライン実行Composable
 * 理由: ステップ管理とパイプライン実行の状態管理
 *
 * @returns パイプライン実行に必要な状態とアクション
 *
 * @example
 * const {
 *   steps,
 *   stepLogs,
 *   processing,
 *   addStep,
 *   executePipeline,
 * } = useFilePoolPipeline()
 *
 * // ステップ追加
 * addStep({
 *   type: 'split_by_tag',
 *   input_file: 'file1',
 *   start_tag: '<section>',
 *   end_tag: '</section>',
 *   output_mode: { mode: 'auto', prefix: 'sec' }
 * })
 *
 * // パイプライン実行
 * const result = await executePipeline(filePool)
 */
export function useFilePoolPipeline() {
  const appStore = useAppStore()

  /**
   * 状態
   */
  const steps = ref<FilePoolStepWithId[]>([])
  const stepLogs = ref<StepResult[]>([])
  const processing = ref<boolean>(false)
  const processingTimeMs = ref<number>(0)

  /**
   * 新規: パイプライン実行状態
   * 理由: 段階的実行と履歴管理を実現
   */
  const executionState = ref<PipelineExecutionState>({
    currentStepIndex: -1,
    mode: 'preview',
    stateHistory: [],
    executedSteps: [],
    lastExecutedAt: null,
  })

  /**
   * 新規: 初期ファイルプール
   * 理由: リセット時に初期状態に戻すため
   */
  const initialFilePool = ref<FilePool | null>(null)

  /**
   * 計算プロパティ
   */
  const hasSteps = computed(() => steps.value.length > 0)
  const canExecute = computed(() => hasSteps.value && !processing.value)
  const enabledSteps = computed(() => steps.value.filter((s) => s.enabled !== false))

  /**
   * 新規: 実行済みかどうか
   */
  const isExecuted = computed(() => executionState.value.currentStepIndex >= 0)

  /**
   * 新規: 次のステップを実行可能か
   */
  const canExecuteNext = computed(
    () =>
      executionState.value.currentStepIndex < steps.value.length - 1 && !processing.value
  )

  /**
   * 新規: 前のステップに戻れるか
   */
  const canExecutePrevious = computed(() => executionState.value.currentStepIndex >= 0)

  /**
   * 新規: 現在のスナップショット
   */
  const currentSnapshot = computed<FilePoolSnapshot | null>(() => {
    const idx = executionState.value.currentStepIndex
    return idx >= 0 ? executionState.value.stateHistory[idx + 1] : null
  })

  /**
   * アクション
   */

  /**
   * ステップを追加
   *
   * @param step - 追加するステップ
   */
  function addStep(step: FilePoolStep): void {
    const stepWithId: FilePoolStepWithId = {
      ...step,
      id: `step_${Date.now()}_${Math.random().toString(36).substring(7)}`,
      enabled: true,
    }
    steps.value.push(stepWithId)
  }

  /**
   * ステップを削除
   *
   * @param stepId - 削除するステップID
   */
  function removeStep(stepId: string): void {
    const index = steps.value.findIndex((s) => s.id === stepId)
    if (index !== -1) {
      steps.value.splice(index, 1)
    }
  }

  /**
   * ステップを更新
   *
   * @param stepId - 更新するステップID
   * @param step - 新しいステップ内容
   */
  function updateStep(stepId: string, step: FilePoolStep): void {
    const index = steps.value.findIndex((s) => s.id === stepId)
    if (index !== -1) {
      const currentStep = steps.value[index]
      steps.value[index] = {
        ...step,
        id: currentStep.id,
        enabled: currentStep.enabled,
      } as FilePoolStepWithId
    }
  }

  /**
   * ステップの有効/無効を切り替え
   *
   * @param stepId - ステップID
   * @param enabled - 有効/無効
   */
  function toggleStep(stepId: string, enabled: boolean): void {
    const step = steps.value.find((s) => s.id === stepId)
    if (step) {
      step.enabled = enabled
    }
  }

  /**
   * すべてのステップをクリア
   */
  function clearSteps(): void {
    steps.value = []
    stepLogs.value = []
    processingTimeMs.value = 0
  }

  /**
   * パイプライン実行
   *
   * @param filePool - 初期ファイルプール
   * @returns 実行結果のファイルプールまたはnull
   */
  async function executePipeline(filePool: FilePool): Promise<FilePool | null> {
    if (!canExecute.value) return null

    processing.value = true
    appStore.setLoading(true)
    stepLogs.value = []

    // 有効なステップのみを抽出（IDを除去）
    const stepsToExecute: FilePoolStep[] = enabledSteps.value.map((s) => {
      const { id, enabled, ...step } = s
      return step as FilePoolStep
    })

    const result = await FilePoolAPI.executePipeline(stepsToExecute, filePool)

    processing.value = false
    appStore.setLoading(false)

    if (result.success) {
      stepLogs.value = result.data.step_results
      processingTimeMs.value = result.data.total_duration_ms

      appStore.addNotification({
        type: 'success',
        message: `パイプライン実行完了: ${result.data.step_results.length}ステップ (${result.data.total_duration_ms}ms)`,
        duration: 3000,
      })

      return result.data.file_pool
    } else {
      appStore.addNotification({
        type: 'error',
        message: `パイプライン実行エラー: ${result.error}`,
        duration: 5000,
      })

      return null
    }
  }

  /**
   * ステッププレビュー
   *
   * @param filePool - 現在のファイルプール
   * @param step - プレビューするステップ
   * @returns プレビュー後のファイルプールまたはnull
   */
  async function previewStep(
    filePool: FilePool,
    step: FilePoolStep
  ): Promise<FilePool | null> {
    processing.value = true
    appStore.setLoading(true)

    const result = await FilePoolAPI.previewStep(filePool, step)

    processing.value = false
    appStore.setLoading(false)

    if (result.success) {
      return result.data.file_pool
    } else {
      appStore.addNotification({
        type: 'error',
        message: `プレビューエラー: ${result.error}`,
        duration: 5000,
      })

      return null
    }
  }

  /**
   * ステップを上に移動
   *
   * @param stepId - 移動するステップID
   */
  function moveStepUp(stepId: string): void {
    const index = steps.value.findIndex((s) => s.id === stepId)
    if (index > 0) {
      const temp = steps.value[index]
      steps.value[index] = steps.value[index - 1]
      steps.value[index - 1] = temp
    }
  }

  /**
   * ステップを下に移動
   *
   * @param stepId - 移動するステップID
   */
  function moveStepDown(stepId: string): void {
    const index = steps.value.findIndex((s) => s.id === stepId)
    if (index < steps.value.length - 1 && index !== -1) {
      const temp = steps.value[index]
      steps.value[index] = steps.value[index + 1]
      steps.value[index + 1] = temp
    }
  }

  /**
   * リセット
   */
  function reset(): void {
    clearSteps()
  }

  /**
   * 新規: 初期ファイルプールを設定
   * 機能: 段階実行の開始点を設定
   * 理由: リセット時やステップ実行開始時に必要
   */
  function setInitialFilePool(filePool: FilePool): void {
    initialFilePool.value = filePool

    // 初期スナップショットを作成
    executionState.value.stateHistory = [
      {
        stepIndex: -1,
        filePool: JSON.parse(JSON.stringify(filePool)), // ディープコピー
        timestamp: new Date().toISOString(),
        changesSummary: '初期状態',
      },
    ]
  }

  /**
   * 新規: 次のステップを実行
   * 機能: 現在のステップの次を1つ実行
   * 理由: ユーザーがステップを1つずつ確認しながら実行できる
   */
  async function executeNextStep(): Promise<FilePool | null> {
    const nextIndex = executionState.value.currentStepIndex + 1
    if (nextIndex >= steps.value.length) return null

    return executeUpToStep(nextIndex)
  }

  /**
   * 新規: 前のステップに戻る
   * 機能: 履歴から前のステップの状態を復元
   * 理由: ユーザーが実行を巻き戻して確認できる
   */
  function executePreviousStep(): FilePool | null {
    const prevIndex = executionState.value.currentStepIndex - 1
    if (prevIndex < -1) return null

    executionState.value.currentStepIndex = prevIndex

    // 履歴から復元
    const snapshot =
      prevIndex >= 0
        ? executionState.value.stateHistory[prevIndex + 1]
        : executionState.value.stateHistory[0]

    return snapshot.filePool
  }

  /**
   * 新規: 指定したステップまで実行
   * 機能: targetStepIndex までのステップを順次実行
   * 理由: ユーザーが特定のステップまでジャンプして実行できる
   *
   * @param targetStepIndex - 実行対象のステップインデックス（0-indexed）
   */
  async function executeUpToStep(targetStepIndex: number): Promise<FilePool | null> {
    if (targetStepIndex < 0 || targetStepIndex >= steps.value.length) {
      return null
    }

    // 既に実行済みの場合は履歴から復元
    if (
      targetStepIndex <= executionState.value.currentStepIndex &&
      executionState.value.stateHistory[targetStepIndex + 1]
    ) {
      executionState.value.currentStepIndex = targetStepIndex
      const snapshot = executionState.value.stateHistory[targetStepIndex + 1]
      return snapshot.filePool
    }

    processing.value = true
    appStore.setLoading(true)

    // 現在の状態から続きを実行
    const startIndex = executionState.value.currentStepIndex + 1
    const currentPool =
      executionState.value.currentStepIndex >= 0 &&
      executionState.value.stateHistory[executionState.value.currentStepIndex + 1]
        ? executionState.value.stateHistory[executionState.value.currentStepIndex + 1]
            .filePool
        : initialFilePool.value || { files: {} }

    // startIndex から targetStepIndex までのステップを抽出
    const stepsToExecute = steps.value
      .slice(startIndex, targetStepIndex + 1)
      .filter((s) => s.enabled !== false)
      .map(({ id, enabled, ...step }) => step as FilePoolStep)

    const result = await FilePoolAPI.executePipeline(stepsToExecute, currentPool)

    processing.value = false
    appStore.setLoading(false)

    if (result.success) {
      // 履歴を更新
      for (let i = 0; i < result.data.step_results.length; i++) {
        const stepResult = result.data.step_results[i]
        const absoluteStepIndex = startIndex + i

        // スナップショットを保存
        executionState.value.stateHistory[absoluteStepIndex + 1] = {
          stepIndex: absoluteStepIndex,
          filePool: JSON.parse(JSON.stringify(result.data.file_pool)),
          timestamp: new Date().toISOString(),
          changesSummary: stepResult.changes_summary,
        }

        executionState.value.executedSteps[absoluteStepIndex] = stepResult
      }

      executionState.value.currentStepIndex = targetStepIndex
      executionState.value.lastExecutedAt = new Date().toISOString()

      appStore.addNotification({
        type: 'success',
        message: `ステップ${targetStepIndex + 1}まで実行完了`,
        duration: 2000,
      })

      return result.data.file_pool
    } else {
      appStore.addNotification({
        type: 'error',
        message: `実行エラー: ${result.error}`,
        duration: 5000,
      })

      return null
    }
  }

  /**
   * 新規: パイプライン実行状態をリセット
   * 機能: 実行履歴をクリアして初期状態に戻す
   * 理由: ユーザーが最初からやり直したい時に使用
   */
  function resetExecution(): void {
    executionState.value = {
      currentStepIndex: -1,
      mode: 'preview',
      stateHistory: initialFilePool.value
        ? [
            {
              stepIndex: -1,
              filePool: JSON.parse(JSON.stringify(initialFilePool.value)),
              timestamp: new Date().toISOString(),
              changesSummary: '初期状態',
            },
          ]
        : [],
      executedSteps: [],
      lastExecutedAt: null,
    }
  }

  return {
    // 状態
    steps,
    stepLogs,
    processing,
    processingTimeMs,
    // 新規状態
    executionState,
    initialFilePool,
    // 計算プロパティ
    hasSteps,
    canExecute,
    enabledSteps,
    // 新規計算プロパティ
    isExecuted,
    canExecuteNext,
    canExecutePrevious,
    currentSnapshot,
    // アクション
    addStep,
    removeStep,
    updateStep,
    toggleStep,
    clearSteps,
    executePipeline,
    previewStep,
    moveStepUp,
    moveStepDown,
    reset,
    // 新規アクション
    setInitialFilePool,
    executeNextStep,
    executePreviousStep,
    executeUpToStep,
    resetExecution,
  }
}
