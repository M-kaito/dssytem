<!--
  PreviewResultDialog - プレビュー結果表示ダイアログ

  機能: ステップのプレビュー実行結果を詳細に表示
  理由: ユーザーがステップの影響を確認してからパイプラインに追加できる
  設計思想:
    - 実行サマリーの明確な表示
    - 入力/出力ファイルの一覧
    - タブ形式でファイル内容をプレビュー
    - パイプラインへの追加アクション
-->

<script setup lang="ts">
import { ref, computed } from 'vue'
import type { FilePool, FilePoolStep, StepResult } from '@/types/file-pool'
import { FILE_POOL_STEP_LABELS } from '@/types/file-pool'

/**
 * Props
 */
const props = defineProps<{
  modelValue: boolean
  step: FilePoolStep | null
  result: FilePool | null
  stepResult: StepResult | null
}>()

/**
 * Emits
 */
const emit = defineEmits<{
  'update:modelValue': [value: boolean]
  'insert-to-pipeline': [step: FilePoolStep]
}>()

/**
 * 内部状態
 */
const activeTab = ref<'input' | 'output' | 'preview'>('output')
const selectedFileId = ref<string | null>(null)

/**
 * 計算プロパティ
 */

// ダイアログの表示/非表示
const dialogVisible = computed({
  get: () => props.modelValue,
  set: (value: boolean) => emit('update:modelValue', value),
})

// ステップ名
const stepLabel = computed(() => {
  if (!props.step) return ''
  return FILE_POOL_STEP_LABELS[props.step.type] || props.step.type
})

// 入力ファイル一覧
const inputFiles = computed<string[]>(() => {
  if (!props.step) return []

  const fileIds: string[] = []

  switch (props.step.type) {
    case 'split_by_tag':
    case 'replace':
    case 'delete_range':
      fileIds.push(props.step.input_file)
      break
    case 'merge':
      fileIds.push(props.step.base_file, props.step.source_file)
      break
    case 'load_file':
      fileIds.push(props.step.file_id)
      break
    case 'save_file':
      fileIds.push(props.step.file_id)
      break
    case 'section_merge':
      fileIds.push(...props.step.input_files)
      break
  }

  return fileIds
})

// 出力ファイル一覧
const outputFiles = computed<string[]>(() => {
  if (!props.result) return []
  return Object.keys(props.result.files)
})

// 選択中のファイル内容
const selectedFileContent = computed<string>(() => {
  if (!selectedFileId.value || !props.result) return ''
  const file = props.result.files[selectedFileId.value]
  return file ? file.content : ''
})

/**
 * アクション
 */

/**
 * ファイルを選択
 */
function selectFile(fileId: string): void {
  selectedFileId.value = fileId
  activeTab.value = 'preview'
}

/**
 * パイプラインに追加
 */
function insertToPipeline(): void {
  if (props.step) {
    emit('insert-to-pipeline', props.step)
  }
  dialogVisible.value = false
}

/**
 * ダイアログを閉じる
 */
function closeDialog(): void {
  dialogVisible.value = false
  selectedFileId.value = null
  activeTab.value = 'output'
}
</script>

<template>
  <v-dialog v-model="dialogVisible" max-width="900" scrollable>
    <v-card>
      <v-card-title class="d-flex justify-space-between align-center">
        <span>プレビュー結果: {{ stepLabel }}</span>
        <v-btn icon="mdi-close" variant="text" size="small" @click="closeDialog"></v-btn>
      </v-card-title>

      <v-divider></v-divider>

      <!-- サマリー -->
      <v-card-text v-if="stepResult" class="pa-3">
        <v-alert type="success" variant="tonal" density="compact">
          <div class="d-flex justify-space-between">
            <span>{{ stepResult.changes_summary }}</span>
            <span class="text-caption">{{ stepResult.duration_ms }}ms</span>
          </div>
        </v-alert>
      </v-card-text>

      <v-divider></v-divider>

      <!-- タブ -->
      <v-tabs v-model="activeTab" density="compact" color="primary">
        <v-tab value="output">出力ファイル ({{ outputFiles.length }})</v-tab>
        <v-tab value="input">入力ファイル ({{ inputFiles.length }})</v-tab>
        <v-tab value="preview" :disabled="!selectedFileId">プレビュー</v-tab>
      </v-tabs>

      <v-divider></v-divider>

      <!-- タブコンテンツ -->
      <v-card-text style="max-height: 400px" class="pa-3">
        <v-window v-model="activeTab">
          <!-- 出力ファイル一覧 -->
          <v-window-item value="output">
            <v-list density="compact">
              <v-list-item
                v-for="fileId in outputFiles"
                :key="fileId"
                @click="selectFile(fileId)"
              >
                <template #prepend>
                  <v-icon icon="mdi-file-cog" color="success"></v-icon>
                </template>
                <v-list-item-title>{{ fileId }}</v-list-item-title>
                <template #append>
                  <v-btn
                    icon="mdi-eye"
                    variant="text"
                    size="small"
                    @click.stop="selectFile(fileId)"
                  ></v-btn>
                </template>
              </v-list-item>
            </v-list>
            <v-alert v-if="outputFiles.length === 0" type="info" variant="tonal" density="compact">
              出力ファイルがありません
            </v-alert>
          </v-window-item>

          <!-- 入力ファイル一覧 -->
          <v-window-item value="input">
            <v-list density="compact">
              <v-list-item v-for="fileId in inputFiles" :key="fileId">
                <template #prepend>
                  <v-icon icon="mdi-file-document" color="blue"></v-icon>
                </template>
                <v-list-item-title>{{ fileId }}</v-list-item-title>
              </v-list-item>
            </v-list>
            <v-alert v-if="inputFiles.length === 0" type="info" variant="tonal" density="compact">
              入力ファイルがありません
            </v-alert>
          </v-window-item>

          <!-- ファイルプレビュー -->
          <v-window-item value="preview">
            <div v-if="selectedFileId">
              <div class="text-subtitle-2 mb-2">{{ selectedFileId }}</div>
              <v-sheet border rounded class="pa-3" style="background-color: #f5f5f5">
                <pre style="white-space: pre-wrap; word-wrap: break-word; font-size: 0.875rem">{{
                  selectedFileContent
                }}</pre>
              </v-sheet>
            </div>
            <v-alert v-else type="info" variant="tonal" density="compact">
              ファイルを選択してください
            </v-alert>
          </v-window-item>
        </v-window>
      </v-card-text>

      <v-divider></v-divider>

      <!-- アクション -->
      <v-card-actions>
        <v-spacer></v-spacer>
        <v-btn variant="outlined" @click="closeDialog">閉じる</v-btn>
        <v-btn color="primary" variant="flat" @click="insertToPipeline">
          パイプラインに追加
        </v-btn>
      </v-card-actions>
    </v-card>
  </v-dialog>
</template>

<style scoped lang="css">
pre {
  margin: 0;
  font-family: 'Courier New', Courier, monospace;
}
</style>
