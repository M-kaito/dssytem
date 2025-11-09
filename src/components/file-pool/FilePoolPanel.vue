<!--
  FilePoolPanel - ファイルプール一覧表示パネル

  機能: ファイルプール内のファイルを一覧表示
  理由: 初期ファイルと生成ファイルを視覚的に区別
  設計思想: ワイヤーフレームの「ファイル」セクションを実装
-->

<script setup lang="ts">
import type { FileEntry } from '@/types/file-pool'

/**
 * Props
 */
const props = defineProps<{
  initialFiles: FileEntry[]
  generatedFiles: FileEntry[]
  selectedFileId: string | null
}>()

/**
 * Emits
 */
const emit = defineEmits<{
  select: [fileId: string]
  edit: [fileId: string]
  remove: [fileId: string]
  export: [fileId: string]
}>()

/**
 * ファイルアイコン取得
 * 機能: ファイルの種類や状態に応じたアイコンを返す
 * 理由: 視覚的にファイルの状態を区別するため
 */
function getFileIcon(file: FileEntry): string {
  // 初期ファイル: 📄 (ドキュメント)
  if (file.source.type === 'loaded') {
    return 'mdi-file-document'
  }

  // 生成ファイル: ⚙️ (歯車)
  if (file.source.type === 'generated') {
    return 'mdi-file-cog'
  }

  return 'mdi-file'
}

/**
 * 新規: ファイルチップの色を取得
 * 機能: ファイルの状態（初期/生成済み）に応じた色を返す
 * 理由: 状態を色で視覚的に区別
 */
function getFileColor(file: FileEntry): string | undefined {
  // 初期ファイル: 青系
  if (file.source.type === 'loaded') {
    return 'blue'
  }

  // 生成ファイル: 緑系
  if (file.source.type === 'generated') {
    return 'success'
  }

  return undefined
}

/**
 * ファイル選択
 */
function selectFile(fileId: string): void {
  emit('select', fileId)
}

/**
 * ファイル削除
 */
function removeFile(event: Event, fileId: string): void {
  event.stopPropagation()
  emit('remove', fileId)
}

/**
 * ファイル編集
 */
function editFile(event: Event, fileId: string): void {
  event.stopPropagation()
  emit('edit', fileId)
}

/**
 * ファイルエクスポート
 */
function handleExport(): void {
  if (props.selectedFileId) {
    emit('export', props.selectedFileId)
  }
}

/**
 * 選択中かどうか
 */
function isSelected(fileId: string): boolean {
  return props.selectedFileId === fileId
}
</script>

<template>
  <v-card elevation="2" class="file-pool-panel">
    <v-card-title class="d-flex justify-space-between align-center">
      <span>【ファイル】</span>
      <v-btn
        size="small"
        variant="text"
        icon="mdi-export"
        @click="handleExport"
        :disabled="!selectedFileId"
      >
        <v-icon>mdi-export</v-icon>
        <v-tooltip activator="parent">選択ファイルを書き出し</v-tooltip>
      </v-btn>
    </v-card-title>

    <v-divider></v-divider>

    <v-card-text class="pa-3">
      <!-- 初期ファイル -->
      <div v-if="initialFiles.length > 0" class="mb-3">
        <div class="text-caption text-grey mb-1">初期:</div>
        <v-chip-group column>
          <v-chip
            v-for="file in initialFiles"
            :key="file.id"
            :color="isSelected(file.id) ? 'primary' : getFileColor(file)"
            :variant="isSelected(file.id) ? 'flat' : 'outlined'"
            size="small"
            @click="selectFile(file.id)"
            class="file-chip"
          >
            <v-icon start :icon="getFileIcon(file)"></v-icon>
            {{ file.name }}
            <template #append>
              <v-icon
                size="x-small"
                icon="mdi-pencil"
                @click="(e: Event) => editFile(e, file.id)"
                class="mr-1"
              ></v-icon>
              <v-icon
                size="x-small"
                icon="mdi-close"
                @click="(e: Event) => removeFile(e, file.id)"
              ></v-icon>
            </template>
          </v-chip>
        </v-chip-group>
      </div>

      <!-- 生成ファイル -->
      <div v-if="generatedFiles.length > 0">
        <div class="text-caption text-grey mb-1">生成:</div>
        <v-chip-group column>
          <v-chip
            v-for="file in generatedFiles"
            :key="file.id"
            :color="isSelected(file.id) ? 'primary' : getFileColor(file)"
            :variant="isSelected(file.id) ? 'flat' : 'outlined'"
            size="small"
            @click="selectFile(file.id)"
            class="file-chip"
          >
            <v-icon start :icon="getFileIcon(file)"></v-icon>
            {{ file.name }}
            <template #append>
              <v-icon
                size="x-small"
                icon="mdi-pencil"
                @click="(e: Event) => editFile(e, file.id)"
                class="mr-1"
              ></v-icon>
              <v-icon
                size="x-small"
                icon="mdi-close"
                @click="(e: Event) => removeFile(e, file.id)"
              ></v-icon>
            </template>
          </v-chip>
        </v-chip-group>
      </div>

      <!-- ファイルがない場合 -->
      <v-alert
        v-if="initialFiles.length === 0 && generatedFiles.length === 0"
        type="info"
        variant="tonal"
        density="compact"
      >
        ファイルを読み込んでください
      </v-alert>
    </v-card-text>
  </v-card>
</template>

<style scoped lang="css">
.file-pool-panel {
  height: 100%;
}

.file-chip {
  cursor: pointer;
  transition: all 0.2s;
}

.file-chip:hover {
  transform: scale(1.02);
}
</style>
