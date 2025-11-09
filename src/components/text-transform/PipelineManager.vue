<!--
  PipelineManager - パイプライン管理UI

  機能: 保存されたパイプラインの一覧表示と読み込み
  理由: 過去のパイプラインを再利用
  設計思想:
    - 最近使用したパイプラインの履歴表示
    - ファイルからのパイプライン読み込み
    - 履歴の管理（削除、クリア）
-->

<script setup lang="ts">
import { ref, computed } from 'vue'
import type { TransformPipeline } from '@/types/text-transform'

/**
 * Props定義
 */
interface Props {
  modelValue: boolean // ダイアログの表示状態
  recentPipelines: TransformPipeline[] // 最近使用したパイプライン
}

const props = defineProps<Props>()

/**
 * Emits定義
 */
interface Emits {
  (e: 'update:modelValue', value: boolean): void
  (e: 'load', path: string): void
  (e: 'select', pipeline: TransformPipeline): void
  (e: 'remove', name: string): void
  (e: 'clear'): void
  (e: 'close'): void
}

const emit = defineEmits<Emits>()

/**
 * ダイアログ表示状態の計算プロパティ
 */
const showDialog = computed({
  get: () => props.modelValue,
  set: (value) => emit('update:modelValue', value),
})

/**
 * ファイル読み込み用のパス
 */
const loadPath = ref<string>('')

/**
 * 最近のパイプライン一覧があるかどうか
 */
const hasRecentPipelines = computed(() => props.recentPipelines.length > 0)

/**
 * パイプラインをファイルから読み込む
 */
function handleLoadFromFile() {
  if (loadPath.value) {
    emit('load', loadPath.value)
    loadPath.value = ''
  }
}

/**
 * 履歴からパイプラインを選択
 *
 * @param pipeline - 選択するパイプライン
 */
function handleSelectPipeline(pipeline: TransformPipeline) {
  emit('select', pipeline)
  showDialog.value = false
}

/**
 * 履歴からパイプラインを削除
 *
 * @param name - 削除するパイプライン名
 */
function handleRemovePipeline(name: string) {
  emit('remove', name)
}

/**
 * すべての履歴をクリア
 */
function handleClearHistory() {
  if (confirm('すべての履歴を削除しますか？')) {
    emit('clear')
  }
}

/**
 * キャンセル処理
 */
function handleCancel() {
  showDialog.value = false
  emit('close')
}

/**
 * 日時のフォーマット
 *
 * @param dateString - ISO形式の日時文字列
 * @returns フォーマットされた日時文字列
 */
function formatDate(dateString?: string): string {
  if (!dateString) return '不明'

  try {
    const date = new Date(dateString)
    return date.toLocaleString('ja-JP', {
      year: 'numeric',
      month: '2-digit',
      day: '2-digit',
      hour: '2-digit',
      minute: '2-digit',
    })
  } catch {
    return '不明'
  }
}
</script>

<template>
  <v-dialog v-model="showDialog" max-width="900" scrollable>
    <v-card>
      <v-card-title class="text-h5 pa-6">
        パイプライン管理
      </v-card-title>

      <v-divider></v-divider>

      <v-card-text class="pa-6" style="max-height: 600px">
        <!-- ファイルから読み込み -->
        <v-card variant="outlined" class="mb-6">
          <v-card-text class="pa-4">
            <div class="text-subtitle-1 mb-4 font-weight-medium">
              ファイルから読み込み
            </div>

            <v-row align="center">
              <v-col cols="12" md="9">
                <v-text-field
                  v-model="loadPath"
                  label="パイプラインファイルのパス"
                  variant="outlined"
                  placeholder="/path/to/pipeline.json"
                  density="compact"
                ></v-text-field>
              </v-col>
              <v-col cols="12" md="3">
                <v-btn
                  color="primary"
                  block
                  :disabled="!loadPath"
                  @click="handleLoadFromFile"
                >
                  読み込み
                </v-btn>
              </v-col>
            </v-row>
          </v-card-text>
        </v-card>

        <!-- 最近使用したパイプライン -->
        <v-card variant="outlined">
          <v-card-text class="pa-4">
            <div class="d-flex align-center justify-space-between mb-4">
              <div class="text-subtitle-1 font-weight-medium">
                最近使用したパイプライン
              </div>
              <v-btn
                v-if="hasRecentPipelines"
                color="error"
                variant="text"
                size="small"
                @click="handleClearHistory"
              >
                すべて削除
              </v-btn>
            </div>

            <!-- パイプライン一覧 -->
            <v-list v-if="hasRecentPipelines" class="pa-0">
              <v-list-item
                v-for="(pipeline, index) in recentPipelines"
                :key="pipeline.name"
                class="pipeline-item"
                @click="handleSelectPipeline(pipeline)"
              >
                <template #prepend>
                  <v-avatar color="primary" size="40">
                    <v-icon>mdi-pipeline</v-icon>
                  </v-avatar>
                </template>

                <v-list-item-title class="font-weight-medium">
                  {{ pipeline.name }}
                </v-list-item-title>

                <v-list-item-subtitle v-if="pipeline.description">
                  {{ pipeline.description }}
                </v-list-item-subtitle>

                <v-list-item-subtitle class="text-caption mt-1">
                  {{ pipeline.steps.length }}ステップ・
                  {{ formatDate(pipeline.created_at) }}
                </v-list-item-subtitle>

                <template #append>
                  <v-btn
                    icon="mdi-delete"
                    size="small"
                    variant="text"
                    color="error"
                    @click.stop="handleRemovePipeline(pipeline.name)"
                  ></v-btn>
                </template>

                <v-divider
                  v-if="index < recentPipelines.length - 1"
                  class="mt-3"
                ></v-divider>
              </v-list-item>
            </v-list>

            <!-- 履歴なし -->
            <v-alert v-else type="info" variant="tonal">
              まだパイプラインの履歴がありません
            </v-alert>
          </v-card-text>
        </v-card>
      </v-card-text>

      <v-divider></v-divider>

      <v-card-actions class="pa-6">
        <v-spacer></v-spacer>
        <v-btn color="grey" variant="outlined" @click="handleCancel">
          閉じる
        </v-btn>
      </v-card-actions>
    </v-card>
  </v-dialog>
</template>

<style scoped lang="css">
/**
 * パイプライン項目のホバースタイル
 */
.pipeline-item {
  cursor: pointer;
  transition: background-color 0.2s;
}

.pipeline-item:hover {
  background-color: rgba(0, 0, 0, 0.04);
}
</style>
