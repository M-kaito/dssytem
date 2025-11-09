<!--
  PipelinePanel - パイプライン管理パネル

  機能: パイプラインステップの表示・管理・実行
  理由: ステップの順序確認と個別実行・全体実行
  設計思想: ワイヤーフレームの「パイプライン」セクションを実装
-->

<script setup lang="ts">
import { computed } from 'vue'
import type { FilePoolStepWithId } from '@/composables/useFilePoolPipeline'
import { FILE_POOL_STEP_LABELS } from '@/types/file-pool'

/**
 * Props
 */
const props = defineProps<{
  steps: FilePoolStepWithId[]
  processing: boolean
  currentStepIndex?: number // 新規: 現在のステップインデックス（-1 = 未実行）
  canExecuteNext?: boolean // 新規: 次のステップを実行可能か
  canExecutePrevious?: boolean // 新規: 前のステップに戻れるか
}>()

/**
 * Emits
 */
const emit = defineEmits<{
  execute: []
  executeStep: [stepId: string]
  removeStep: [stepId: string]
  toggleStep: [stepId: string, enabled: boolean]
  moveUp: [stepId: string]
  moveDown: [stepId: string]
  // 新規イベント
  stepForward: [] // 次のステップを実行
  stepBackward: [] // 前のステップに戻る
  reset: [] // リセット
  executeUpToStep: [stepIndex: number] // 指定ステップまで実行
}>()

/**
 * ステップの表示ラベル取得
 */
function getStepLabel(step: FilePoolStepWithId): string {
  return FILE_POOL_STEP_LABELS[step.type] || step.type
}

/**
 * ステップの詳細情報取得
 */
function getStepDetails(step: FilePoolStepWithId): string {
  switch (step.type) {
    case 'split_by_tag':
      return `📄${step.input_file} → 📄${step.output_mode.prefix}*`

    case 'replace':
      if (step.output_mode.mode === 'in_place') {
        return `📄${step.input_file}`
      } else {
        return `📄${step.input_file} → 📄${step.output_mode.file_id}`
      }

    case 'merge':
      return `📄${step.base_file}+${step.source_file} → 📄${step.output_file}`

    case 'delete_range':
      if (step.output_mode.mode === 'in_place') {
        return `📄${step.input_file}`
      } else {
        return `📄${step.input_file} → 📄${step.output_mode.file_id}`
      }

    case 'load_file':
      return `📄${step.file_id}`

    case 'save_file':
      return `📄${step.file_id} → ${step.path}`

    case 'section_merge':
      return `📄${step.input_files.slice(0, 2).join(', ')}${
        step.input_files.length > 2 ? ` 他${step.input_files.length - 2}` : ''
      } → 多数`

    default:
      return ''
  }
}

/**
 * ステップを上に移動
 */
function moveStepUp(stepId: string): void {
  emit('moveUp', stepId)
}

/**
 * ステップを下に移動
 */
function moveStepDown(stepId: string): void {
  emit('moveDown', stepId)
}

/**
 * ステップを削除
 */
function removeStep(stepId: string): void {
  emit('removeStep', stepId)
}

/**
 * ステップ実行
 */
function executeStep(stepId: string): void {
  emit('executeStep', stepId)
}

/**
 * ステップの有効/無効切り替え
 */
function toggleStep(stepId: string, enabled: boolean): void {
  emit('toggleStep', stepId, enabled)
}

/**
 * 全体実行
 */
function executeAll(): void {
  emit('execute')
}

/**
 * ステップインデックス取得
 */
function getStepIndex(stepId: string): number {
  return props.steps.findIndex((s) => s.id === stepId)
}

/**
 * 上に移動可能か
 */
function canMoveUp(stepId: string): boolean {
  return getStepIndex(stepId) > 0
}

/**
 * 下に移動可能か
 */
function canMoveDown(stepId: string): boolean {
  const index = getStepIndex(stepId)
  return index >= 0 && index < props.steps.length - 1
}

/**
 * 新規: 進捗パーセンテージを計算
 */
const progressPercentage = computed(() => {
  if (props.steps.length === 0) return 0
  const current = (props.currentStepIndex ?? -1) + 1
  return (current / props.steps.length) * 100
})

/**
 * 新規: ステップの実行状態アイコンを取得
 */
function getStepStatusIcon(index: number): string {
  const current = props.currentStepIndex ?? -1
  if (index < current) return 'mdi-check-circle'
  if (index === current) return 'mdi-play-circle'
  return 'mdi-circle-outline'
}

/**
 * 新規: ステップの実行状態色を取得
 */
function getStepStatusColor(index: number): string {
  const current = props.currentStepIndex ?? -1
  if (index < current) return 'success'
  if (index === current) return 'primary'
  return 'grey'
}

/**
 * 新規: ステップ番号のクラスを取得
 */
function getStepNumberClass(index: number): string {
  const current = props.currentStepIndex ?? -1
  if (index <= current) return 'step-number-executed'
  if (index === current + 1) return 'step-number-current'
  return ''
}

/**
 * 新規: ステップカードをクリックして指定ステップまで実行
 * 機能: クリックしたステップまでパイプラインを実行
 * 理由: ユーザーが任意のステップまで一気にジャンプできる
 */
function handleStepCardClick(index: number): void {
  if (props.processing) return
  emit('executeUpToStep', index)
}
</script>

<template>
  <v-card elevation="2" class="pipeline-panel">
    <v-card-title class="d-flex justify-space-between align-center">
      <span>【パイプライン】</span>

      <!-- コントロールボタン群 -->
      <div class="d-flex gap-2">
        <v-btn
          size="small"
          variant="outlined"
          prepend-icon="mdi-step-backward"
          @click="emit('stepBackward')"
          :disabled="!canExecutePrevious || processing"
        >
          戻る
        </v-btn>

        <v-btn
          size="small"
          variant="outlined"
          prepend-icon="mdi-step-forward"
          @click="emit('stepForward')"
          :disabled="!canExecuteNext || processing"
        >
          次へ
        </v-btn>

        <v-btn
          color="primary"
          size="small"
          prepend-icon="mdi-play"
          @click="executeAll"
          :disabled="steps.length === 0 || processing"
          :loading="processing"
        >
          全体実行
        </v-btn>

        <v-btn
          size="small"
          variant="outlined"
          prepend-icon="mdi-refresh"
          @click="emit('reset')"
          :disabled="(currentStepIndex ?? -1) < 0 || processing"
        >
          リセット
        </v-btn>
      </div>
    </v-card-title>

    <v-divider></v-divider>

    <!-- 進捗インジケーター -->
    <v-card-text v-if="steps.length > 0" class="pa-2">
      <div class="d-flex align-center">
        <span class="text-caption mr-2">進捗:</span>
        <v-progress-linear
          :model-value="progressPercentage"
          height="8"
          rounded
          color="primary"
          class="flex-grow-1"
        ></v-progress-linear>
        <span class="text-caption ml-2">
          {{ (currentStepIndex ?? -1) + 1 }} / {{ steps.length }}
        </span>
      </div>
    </v-card-text>

    <v-divider v-if="steps.length > 0"></v-divider>

    <v-card-text class="pa-3">
      <!-- ステップリスト -->
      <div v-if="steps.length > 0" class="steps-list">
        <v-card
          v-for="(step, index) in steps"
          :key="step.id"
          :class="[
            'step-card',
            {
              'step-disabled': step.enabled === false,
              'step-executed': index <= (currentStepIndex ?? -1),
              'step-current': index === (currentStepIndex ?? -1) + 1,
            },
          ]"
          variant="outlined"
          @click="handleStepCardClick(index)"
        >
          <v-card-text class="pa-2">
            <div class="d-flex align-center">
              <!-- 実行状態アイコン -->
              <v-icon :color="getStepStatusColor(index)" class="mr-2">
                {{ getStepStatusIcon(index) }}
              </v-icon>

              <!-- ステップ番号 -->
              <div :class="['step-number', getStepNumberClass(index)]">
                {{ index + 1 }}
              </div>

              <!-- ステップ情報 -->
              <div class="flex-grow-1 mx-2">
                <div class="text-subtitle-2">{{ getStepLabel(step) }}</div>
                <div class="text-caption text-grey">
                  {{ getStepDetails(step) }}
                </div>
              </div>

              <!-- アクション -->
              <div class="d-flex align-center gap-1">
                <!-- 有効/無効トグル -->
                <v-switch
                  :model-value="step.enabled !== false"
                  density="compact"
                  hide-details
                  color="primary"
                  @update:model-value="(val: boolean | null) => toggleStep(step.id, val ?? false)"
                ></v-switch>

                <!-- メニューボタン -->
                <v-menu>
                  <template #activator="{ props: menuProps }">
                    <v-btn
                      icon="mdi-dots-vertical"
                      size="x-small"
                      variant="text"
                      v-bind="menuProps"
                    ></v-btn>
                  </template>

                  <v-list density="compact">
                    <v-list-item
                      prepend-icon="mdi-arrow-up"
                      title="上に移動"
                      @click="moveStepUp(step.id)"
                      :disabled="!canMoveUp(step.id)"
                    ></v-list-item>

                    <v-list-item
                      prepend-icon="mdi-arrow-down"
                      title="下に移動"
                      @click="moveStepDown(step.id)"
                      :disabled="!canMoveDown(step.id)"
                    ></v-list-item>

                    <v-divider></v-divider>

                    <v-list-item
                      prepend-icon="mdi-play"
                      title="このステップのみ実行"
                      @click="executeStep(step.id)"
                    ></v-list-item>

                    <v-divider></v-divider>

                    <v-list-item
                      prepend-icon="mdi-delete"
                      title="削除"
                      @click="removeStep(step.id)"
                      class="text-error"
                    ></v-list-item>
                  </v-list>
                </v-menu>
              </div>
            </div>
          </v-card-text>
        </v-card>
      </div>

      <!-- ステップがない場合 -->
      <v-alert
        v-else
        type="info"
        variant="tonal"
        density="compact"
      >
        プレビューエリアから操作をパイプラインに追加してください
      </v-alert>
    </v-card-text>
  </v-card>
</template>

<style scoped lang="css">
.pipeline-panel {
  height: 100%;
}

.steps-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.step-card {
  transition: all 0.2s;
  cursor: pointer;
}

.step-card:hover {
  background-color: rgba(0, 0, 0, 0.02);
  transform: translateY(-2px);
  box-shadow: 0 4px 8px rgba(0, 0, 0, 0.1);
}

.step-disabled {
  opacity: 0.5;
}

.step-number {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 32px;
  height: 32px;
  border-radius: 50%;
  background-color: rgb(var(--v-theme-primary));
  color: white;
  font-weight: bold;
  font-size: 0.875rem;
}

.step-disabled .step-number {
  background-color: rgb(var(--v-theme-grey));
}

/* 新規: 実行済みステップの背景色 */
.step-executed {
  background-color: rgba(76, 175, 80, 0.05);
}

/* 新規: 現在のステップの強調表示 */
.step-current {
  background-color: rgba(33, 150, 243, 0.1);
  border-color: rgb(33, 150, 243) !important;
  border-width: 2px !important;
}

/* 新規: 実行済みステップ番号 */
.step-number-executed {
  background-color: rgb(76, 175, 80);
}

/* 新規: 現在のステップ番号（点滅アニメーション） */
.step-number-current {
  background-color: rgb(33, 150, 243);
  animation: pulse 1.5s infinite;
}

@keyframes pulse {
  0%,
  100% {
    opacity: 1;
  }
  50% {
    opacity: 0.6;
  }
}

.gap-2 {
  gap: 8px;
}
</style>
