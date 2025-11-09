<!--
  TextTransformView - テキスト変換パイプライン

  機能: 複数の変換ステップを組み合わせたテキスト加工
  理由: 繰り返し使う変換処理を自動化
  設計思想:
    - パイプライン方式で柔軟な変換処理
    - プレビュー機能で結果を事前確認
    - パイプラインの保存/読み込み
-->

<script setup lang="ts">
import { ref, computed } from 'vue'
import { useTextTransform } from '@/composables/useTextTransform'
import { usePipeline } from '@/composables/usePipeline'
import type { TransformStep, TransformStepWithId } from '@/types/text-transform'
import { STEP_TYPE_LABELS, CASE_MODE_LABELS } from '@/types/text-transform'
import StepEditor from '@/components/text-transform/StepEditor.vue'
import PipelineManager from '@/components/text-transform/PipelineManager.vue'
import LogViewer from '@/components/text-transform/LogViewer.vue'

/**
 * テキスト変換ロジック
 * 理由: 状態とアクションをComposableから取得
 */
const {
  inputText,
  outputText,
  steps,
  stepLogs,
  processing,
  processingTimeMs,
  hasSteps,
  canExecute,
  addStep,
  removeStep,
  updateStep,
  clearSteps,
  executeTransform,
  previewTransform,
  reset,
} = useTextTransform()

/**
 * パイプライン管理ロジック
 * 理由: 保存/読み込み機能をComposableから取得
 */
const {
  recentPipelines,
  loading: pipelineLoading,
  createPipeline,
  savePipeline,
  loadPipeline,
  clearCurrentPipeline,
  removeFromRecentPipelines,
  clearRecentPipelines,
} = usePipeline()

/**
 * ビュー状態管理
 * 理由: UI固有の状態を管理
 */
// アクティブタブ（入出力 / ステップ管理 / ログ）
const activeTab = ref<string>('io')

// ステップエディタの表示状態
const showStepEditor = ref<boolean>(false)

// 編集中のステップ（新規追加の場合はnull）
const editingStep = ref<{ step: TransformStepWithId; index: number } | null>(null)

// パイプライン管理ダイアログの表示状態
const showPipelineDialog = ref<boolean>(false)

// パイプライン保存ダイアログの表示状態
const showSaveDialog = ref<boolean>(false)

// 保存するパイプライン名
const pipelineName = ref<string>('')

// 保存するパイプラインの説明
const pipelineDescription = ref<string>('')

// 保存先パス
const savePath = ref<string>('')

/**
 * 計算プロパティ
 */
// ローディング状態（いずれかがtrueならローディング中）
const isLoading = computed(() => processing.value || pipelineLoading.value)

// ステップ数の表示テキスト
const stepCountText = computed(() => {
  const total = steps.value.length
  const enabled = steps.value.filter((s) => s.enabled !== false).length
  return total === enabled ? `${total}ステップ` : `${enabled}/${total}ステップ有効`
})

/**
 * ステップ追加ダイアログを開く
 * 機能: 新規ステップを追加するためのエディタを表示
 */
function openStepEditor() {
  editingStep.value = null
  showStepEditor.value = true
}

/**
 * ステップ編集ダイアログを開く
 * 機能: 既存ステップを編集するためのエディタを表示
 *
 * @param step - 編集するステップ
 * @param index - ステップのインデックス
 */
function editStep(step: TransformStepWithId, index: number) {
  editingStep.value = { step, index }
  showStepEditor.value = true
}

/**
 * ステップを保存
 * 機能: エディタで編集したステップを反映
 *
 * @param step - 保存するステップ
 */
function saveStep(step: TransformStep) {
  if (editingStep.value) {
    // 既存ステップの更新
    const stepWithId = steps.value[editingStep.value.index]
    updateStep(stepWithId.id, step)
  } else {
    // 新規ステップの追加
    addStep(step)
  }
  showStepEditor.value = false
  editingStep.value = null
}

/**
 * ステップエディタを閉じる
 */
function closeStepEditor() {
  showStepEditor.value = false
  editingStep.value = null
}

/**
 * パイプライン管理ダイアログを開く
 */
function openPipelineDialog() {
  showPipelineDialog.value = true
}

/**
 * パイプライン管理ダイアログを閉じる
 */
function closePipelineDialog() {
  showPipelineDialog.value = false
}

/**
 * パイプライン保存ダイアログを開く
 */
function openSaveDialog() {
  pipelineName.value = ''
  pipelineDescription.value = ''
  savePath.value = ''
  showSaveDialog.value = true
}

/**
 * パイプライン保存ダイアログを閉じる
 */
function closeSaveDialog() {
  showSaveDialog.value = false
  pipelineName.value = ''
  pipelineDescription.value = ''
  savePath.value = ''
}

/**
 * パイプラインを保存
 * 機能: 現在のステップをパイプラインとして保存
 */
async function handleSavePipeline() {
  if (!pipelineName.value || !savePath.value) return

  const pipeline = createPipeline(
    pipelineName.value,
    steps.value,
    pipelineDescription.value || undefined
  )

  const success = await savePipeline(pipeline, savePath.value)
  if (success) {
    closeSaveDialog()
  }
}

/**
 * パイプラインを読み込んで適用
 * 機能: 保存されたパイプラインを読み込んでステップに設定
 *
 * @param path - パイプラインファイルのパス
 */
async function handleLoadPipeline(path: string) {
  const pipeline = await loadPipeline(path)
  if (pipeline) {
    // 既存のステップをクリア
    clearSteps()
    // パイプラインのステップを追加
    pipeline.steps.forEach((step) => addStep(step))
    closePipelineDialog()
  }
}

/**
 * 変換プレビューを実行
 * 機能: 結果を確認するためのプレビュー実行
 */
async function handlePreview() {
  await previewTransform()
  // プレビュー後はログタブに切り替え
  activeTab.value = 'logs'
}

/**
 * 変換を実行
 * 機能: パイプラインを実行して結果を取得
 */
async function handleExecute() {
  await executeTransform()
}

/**
 * リセット処理
 * 機能: すべての状態をクリア
 */
function handleReset() {
  reset()
  clearSteps()
  clearCurrentPipeline()
  activeTab.value = 'io'
}

/**
 * ステップの有効/無効を切り替え
 * 機能: ステップのenabledプロパティを更新
 *
 * @param stepId - ステップID
 * @param enabled - 有効/無効
 */
function toggleStepEnabled(stepId: string, enabled: boolean | null) {
  const step = steps.value.find((s: TransformStepWithId) => s.id === stepId)
  if (step) {
    const { id, enabled: _, ...stepWithoutId } = step
    updateStep(id, { ...stepWithoutId, enabled: enabled ?? true } as unknown as TransformStep)
  }
}
</script>

<template>
  <v-container fluid class="tool-container">
    <v-row justify="center" class="mt-8">
      <v-col cols="12" md="10" lg="10">
        <v-card elevation="2" class="glass-card">
          <!-- ツールヘッダー -->
          <v-card-title class="tool-header text-h4 pa-6">
            <div class="icon-wrapper bg-primary">
              <v-icon color="primary" size="32">mdi-pipeline</v-icon>
            </div>
            <span class="ml-4">テキスト変換パイプライン</span>
            <v-spacer></v-spacer>
            <v-chip v-if="hasSteps" color="primary" variant="tonal">
              {{ stepCountText }}
            </v-chip>
          </v-card-title>

          <v-divider class="divider-subtle"></v-divider>

          <!-- タブ -->
          <v-tabs v-model="activeTab" class="pa-4">
            <v-tab value="io">
              <v-icon start>mdi-text-box-outline</v-icon>
              入出力
            </v-tab>
            <v-tab value="steps">
              <v-icon start>mdi-format-list-numbered</v-icon>
              ステップ管理
            </v-tab>
            <v-tab value="logs" :disabled="!stepLogs.length">
              <v-icon start>mdi-file-document-outline</v-icon>
              実行ログ
            </v-tab>
          </v-tabs>

          <v-divider class="divider-subtle"></v-divider>

          <!-- タブコンテンツ -->
          <v-card-text class="pa-6">
            <v-window v-model="activeTab">
              <!-- 入出力タブ -->
              <v-window-item value="io">
                <v-row>
                  <v-col cols="12" md="6">
                    <v-textarea
                      v-model="inputText"
                      label="入力テキスト"
                      variant="outlined"
                      class="glass-input"
                      rows="15"
                      auto-grow
                      placeholder="変換対象のテキストを入力..."
                    ></v-textarea>
                  </v-col>
                  <v-col cols="12" md="6">
                    <v-textarea
                      v-model="outputText"
                      label="出力テキスト"
                      variant="outlined"
                      class="glass-input"
                      rows="15"
                      readonly
                      placeholder="変換結果がここに表示されます"
                    ></v-textarea>
                  </v-col>
                </v-row>

                <!-- 処理時間表示 -->
                <v-alert
                  v-if="processingTimeMs > 0"
                  type="success"
                  variant="tonal"
                  class="glass-primary mt-4"
                >
                  処理完了: {{ processingTimeMs }}ms
                </v-alert>
              </v-window-item>

              <!-- ステップ管理タブ -->
              <v-window-item value="steps">
                <div class="steps-container">
                  <!-- ステップがない場合 -->
                  <v-alert
                    v-if="!hasSteps"
                    type="info"
                    variant="tonal"
                    class="glass-primary mb-4"
                  >
                    変換ステップを追加してください
                  </v-alert>

                  <!-- ステップリスト -->
                  <v-list v-if="hasSteps" class="mb-4">
                    <v-list-item
                      v-for="(step, index) in steps"
                      :key="step.id"
                      class="step-item"
                    >
                      <template #prepend>
                        <v-avatar color="primary" size="36">
                          {{ index + 1 }}
                        </v-avatar>
                      </template>

                      <v-list-item-title class="font-weight-medium">
                        {{ STEP_TYPE_LABELS[step.type] }}
                      </v-list-item-title>

                      <v-list-item-subtitle class="text-caption">
                        <!-- ステップの詳細情報を表示 -->
                        <template v-if="step.type === 'regex_replace'">
                          パターン: {{ step.pattern }}
                        </template>
                        <template v-else-if="step.type === 'case_convert'">
                          モード: {{ CASE_MODE_LABELS[step.mode] }}
                        </template>
                        <template v-else-if="step.type === 'line_filter'">
                          パターン: {{ step.pattern }}
                        </template>
                        <template v-else-if="step.type === 'add_prefix'">
                          プレフィックス: {{ step.prefix }}
                        </template>
                        <template v-else-if="step.type === 'add_suffix'">
                          サフィックス: {{ step.suffix }}
                        </template>
                      </v-list-item-subtitle>

                      <template #append>
                        <div class="d-flex align-center">
                          <!-- 有効/無効トグル -->
                          <v-switch
                            :model-value="step.enabled !== false"
                            density="compact"
                            hide-details
                            color="primary"
                            class="mr-2"
                            @update:model-value="(enabled: boolean | null) => toggleStepEnabled(step.id, enabled)"
                          ></v-switch>

                          <!-- 編集ボタン -->
                          <v-btn
                            icon="mdi-pencil"
                            size="small"
                            variant="text"
                            @click="editStep(step, index)"
                          ></v-btn>

                          <!-- 削除ボタン -->
                          <v-btn
                            icon="mdi-delete"
                            size="small"
                            variant="text"
                            color="error"
                            @click="removeStep(step.id)"
                          ></v-btn>
                        </div>
                      </template>
                    </v-list-item>
                  </v-list>

                  <!-- ステップ追加ボタン -->
                  <div class="text-center">
                    <v-btn
                      color="primary"
                      size="large"
                      prepend-icon="mdi-plus"
                      @click="openStepEditor"
                    >
                      ステップを追加
                    </v-btn>
                  </div>
                </div>
              </v-window-item>

              <!-- ログタブ -->
              <v-window-item value="logs">
                <log-viewer :logs="stepLogs" :processing-time-ms="processingTimeMs" />
              </v-window-item>
            </v-window>
          </v-card-text>

          <v-divider class="divider-subtle"></v-divider>

          <!-- アクション -->
          <v-card-actions class="pa-6">
            <v-btn
              color="info"
              variant="outlined"
              class="hover-lift"
              prepend-icon="mdi-folder-open"
              @click="openPipelineDialog"
            >
              パイプライン管理
            </v-btn>

            <v-btn
              v-if="hasSteps"
              color="info"
              variant="outlined"
              class="hover-lift ml-2"
              prepend-icon="mdi-content-save"
              @click="openSaveDialog"
            >
              パイプライン保存
            </v-btn>

            <v-spacer></v-spacer>

            <v-btn
              color="warning"
              variant="outlined"
              class="hover-lift"
              prepend-icon="mdi-refresh"
              @click="handleReset"
            >
              リセット
            </v-btn>

            <v-btn
              color="info"
              size="large"
              class="hover-lift press-effect ml-2"
              prepend-icon="mdi-eye"
              :disabled="!canExecute"
              :loading="isLoading"
              @click="handlePreview"
            >
              プレビュー
            </v-btn>

            <v-btn
              color="primary"
              size="large"
              class="hover-lift press-effect ml-2"
              prepend-icon="mdi-play"
              :disabled="!canExecute"
              :loading="isLoading"
              @click="handleExecute"
            >
              実行
            </v-btn>
          </v-card-actions>
        </v-card>
      </v-col>
    </v-row>

    <!-- ステップエディタダイアログ -->
    <step-editor
      v-model="showStepEditor"
      :step="editingStep?.step"
      @save="saveStep"
      @close="closeStepEditor"
    />

    <!-- パイプライン管理ダイアログ -->
    <pipeline-manager
      v-model="showPipelineDialog"
      :recent-pipelines="recentPipelines"
      @load="handleLoadPipeline"
      @select="
        (pipeline) => {
          clearSteps()
          pipeline.steps.forEach((step) => addStep(step))
          showPipelineDialog = false
        }
      "
      @remove="removeFromRecentPipelines"
      @clear="clearRecentPipelines"
      @close="closePipelineDialog"
    />

    <!-- パイプライン保存ダイアログ（仮実装） -->
    <v-dialog v-model="showSaveDialog" max-width="600">
      <v-card>
        <v-card-title class="text-h5 pa-6">
          パイプラインを保存
        </v-card-title>

        <v-divider></v-divider>

        <v-card-text class="pa-6">
          <v-text-field
            v-model="pipelineName"
            label="パイプライン名"
            variant="outlined"
            class="mb-4"
            required
          ></v-text-field>

          <v-textarea
            v-model="pipelineDescription"
            label="説明（オプション）"
            variant="outlined"
            rows="3"
            class="mb-4"
          ></v-textarea>

          <v-text-field
            v-model="savePath"
            label="保存先パス"
            variant="outlined"
            placeholder="/path/to/pipeline.json"
            required
          ></v-text-field>
        </v-card-text>

        <v-divider></v-divider>

        <v-card-actions class="pa-6">
          <v-spacer></v-spacer>
          <v-btn
            color="grey"
            variant="outlined"
            @click="closeSaveDialog"
          >
            キャンセル
          </v-btn>
          <v-btn
            color="primary"
            :disabled="!pipelineName || !savePath"
            @click="handleSavePipeline"
          >
            保存
          </v-btn>
        </v-card-actions>
      </v-card>
    </v-dialog>
  </v-container>
</template>

<style scoped lang="css">
/**
 * ツールページ共通スタイル - ガラス質感と呼吸感
 *
 * 機能: 透明感のある洗練されたツールUI
 * 理由: 光の階層による立体的な呼吸感の演出
 */

/* コンテナ */
.tool-container {
  padding: var(--spacing-6);
}

/* ツールヘッダー */
.tool-header {
  display: flex;
  align-items: center;
  font-weight: var(--font-weight-medium);
  color: var(--neutral-800);
  letter-spacing: var(--letter-spacing-tight);
}

/* アイコンラッパー */
.icon-wrapper {
  width: 56px;
  height: 56px;
  border-radius: var(--radius-xl);
  display: flex;
  justify-content: center;
  align-items: center;
}

.bg-primary {
  background: rgba(33, 150, 243, 0.08);
}

/* ディバイダー */
.divider-subtle {
  opacity: 0.12;
}

/* ステップ管理コンテナ */
.steps-container {
  min-height: 400px;
}

/* ステップアイテム */
.step-item {
  border-left: 3px solid transparent;
  transition: border-color 0.2s;
}

.step-item:hover {
  border-left-color: rgb(var(--v-theme-primary));
  background-color: rgba(0, 0, 0, 0.02);
}
</style>
