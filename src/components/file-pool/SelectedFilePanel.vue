<!--
  SelectedFilePanel - 選択ファイル表示パネル

  機能: 選択されたファイルの内容を表示
  理由: パイプライン実行後の現在の状態を確認
  設計思想: ワイヤーフレームの「選択ファイル」セクションを実装
-->

<script setup lang="ts">
import { computed } from 'vue'
import type { FileEntry } from '@/types/file-pool'

/**
 * Props
 */
const props = defineProps<{
  file: FileEntry | null
}>()

/**
 * 行数カウント
 */
const lineCount = computed(() => {
  if (!props.file) return 0
  return props.file.content.split('\n').length
})

/**
 * 文字数カウント
 */
const charCount = computed(() => {
  if (!props.file) return 0
  return props.file.content.length
})

/**
 * ファイル由来のラベル
 */
const sourceLabel = computed(() => {
  if (!props.file) return ''

  if (props.file.source.type === 'loaded') {
    return `読み込み: ${props.file.source.path}`
  } else {
    return `生成 (${props.file.source.operation}) - Step ${props.file.source.step_index + 1}`
  }
})
</script>

<template>
  <v-card elevation="2" class="selected-file-panel">
    <v-card-title class="d-flex justify-space-between align-center">
      <span>【選択ファイル】</span>
      <span v-if="file" class="text-caption text-grey">
        対象: {{ file.name }}
      </span>
    </v-card-title>

    <v-divider></v-divider>

    <v-card-text class="pa-0">
      <div v-if="file">
        <!-- ファイル情報 -->
        <div class="pa-3 bg-grey-lighten-5">
          <div class="text-caption text-grey mb-1">{{ sourceLabel }}</div>
          <div class="text-caption text-grey">
            {{ lineCount }} 行 / {{ charCount }} 文字
          </div>
        </div>

        <!-- ファイル内容 -->
        <v-textarea
          :model-value="file.content"
          readonly
          variant="outlined"
          hide-details
          rows="15"
          class="file-content-area"
          no-resize
        ></v-textarea>
      </div>

      <v-alert
        v-else
        type="info"
        variant="tonal"
        class="ma-3"
      >
        ファイルを選択してください
      </v-alert>
    </v-card-text>
  </v-card>
</template>

<style scoped lang="css">
.selected-file-panel {
  height: 100%;
  display: flex;
  flex-direction: column;
}

.file-content-area {
  font-family: 'Consolas', 'Monaco', 'Courier New', monospace;
  font-size: 0.875rem;
}

:deep(.file-content-area .v-field) {
  border-radius: 0;
}

:deep(.file-content-area textarea) {
  line-height: 1.5;
}
</style>
