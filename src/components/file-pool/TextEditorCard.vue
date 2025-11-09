<!--
  TextEditorCard - テキストエディタカード

  機能: 新規ファイル作成と既存ファイル編集
  理由: 直接テキスト入力でファイルを作成・編集可能にする
  設計思想: 使いやすいエディタUIでファイルプール管理を簡素化
-->

<script setup lang="ts">
import { ref, watch } from 'vue'
import type { FileEntry } from '@/types/file-pool'

/**
 * Props
 */
const props = defineProps<{
  editingFile: FileEntry | null
}>()

/**
 * Emits
 */
const emit = defineEmits<{
  add: [fileName: string, content: string]
  update: [fileId: string, content: string]
  clear: []
}>()

/**
 * 状態
 */
const fileName = ref<string>('')
const content = ref<string>('')
const isEditMode = ref<boolean>(false)

/**
 * 編集中のファイルが変更されたら内容を読み込む
 */
watch(
  () => props.editingFile,
  (newFile) => {
    if (newFile) {
      fileName.value = newFile.name
      content.value = newFile.content
      isEditMode.value = true
    } else {
      // 編集モード解除時はクリアしない（ユーザーが入力中の可能性）
    }
  },
  { immediate: true }
)

/**
 * ファイルプールに追加
 */
function handleAdd(): void {
  if (!fileName.value.trim() || !content.value) {
    return
  }

  emit('add', fileName.value.trim(), content.value)
  handleClear()
}

/**
 * ファイルを更新
 */
function handleUpdate(): void {
  if (!props.editingFile || !content.value) {
    return
  }

  emit('update', props.editingFile.id, content.value)
  handleClear()
}

/**
 * クリア
 */
function handleClear(): void {
  fileName.value = ''
  content.value = ''
  isEditMode.value = false
  emit('clear')
}

/**
 * 追加ボタンが有効か
 */
const canAdd = computed(() => {
  return fileName.value.trim() !== '' && content.value !== ''
})

/**
 * 更新ボタンが有効か
 */
const canUpdate = computed(() => {
  return isEditMode.value && props.editingFile !== null && content.value !== ''
})
</script>

<script lang="ts">
import { computed } from 'vue'
</script>

<template>
  <v-card elevation="2" class="text-editor-card">
    <v-card-title class="d-flex justify-space-between align-center">
      <span>【テキストエディタ】</span>
      <v-chip v-if="isEditMode" color="warning" size="small">
        編集中: {{ editingFile?.name }}
      </v-chip>
    </v-card-title>

    <v-divider></v-divider>

    <v-card-text>
      <!-- ファイル名入力 -->
      <v-text-field
        v-model="fileName"
        label="ファイル名"
        density="compact"
        variant="outlined"
        :disabled="isEditMode"
        placeholder="例: input.txt"
        class="mb-3"
      ></v-text-field>

      <!-- テキスト入力エリア -->
      <v-textarea
        v-model="content"
        label="テキスト"
        variant="outlined"
        rows="12"
        no-resize
        placeholder="ここにテキストを入力..."
        class="editor-textarea"
      ></v-textarea>

      <!-- アクションボタン -->
      <div class="d-flex gap-2 mt-3">
        <v-btn
          v-if="!isEditMode"
          color="primary"
          prepend-icon="mdi-plus"
          @click="handleAdd"
          :disabled="!canAdd"
          block
        >
          ファイルプールに追加
        </v-btn>

        <template v-else>
          <v-btn
            color="primary"
            prepend-icon="mdi-content-save"
            @click="handleUpdate"
            :disabled="!canUpdate"
            class="flex-grow-1"
          >
            更新
          </v-btn>

          <v-btn
            color="secondary"
            prepend-icon="mdi-plus"
            @click="handleAdd"
            :disabled="!canAdd"
            class="flex-grow-1"
          >
            新規追加
          </v-btn>
        </template>

        <v-btn
          color="grey"
          variant="outlined"
          prepend-icon="mdi-close"
          @click="handleClear"
        >
          クリア
        </v-btn>
      </div>
    </v-card-text>
  </v-card>
</template>

<style scoped lang="css">
.text-editor-card {
  height: 100%;
}

.editor-textarea {
  font-family: 'Consolas', 'Monaco', 'Courier New', monospace;
  font-size: 0.875rem;
}

:deep(.editor-textarea textarea) {
  line-height: 1.5;
}

.gap-2 {
  gap: 8px;
}
</style>
