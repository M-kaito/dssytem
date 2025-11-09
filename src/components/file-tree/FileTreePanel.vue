<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import type { FileNode, FileTreeMeta } from '@/types/file'
import FileTreeItem from './FileTreeItem.vue'

const props = defineProps<{
  rootPath: string
  nodes: FileNode[]
  selectedId: string | null
  expandedIds: string[]
  loading?: boolean
  searchTerm?: string
  meta?: Record<string, FileTreeMeta>
}>()

const emit = defineEmits<{
  (e: 'refresh'): void
  (e: 'select', node: FileNode): void
  (e: 'open', node: FileNode): void
  (e: 'toggle', node: FileNode): void
  (e: 'create-file', parentPath: string): void
  (e: 'create-directory', parentPath: string): void
  (e: 'rename', node: FileNode): void
  (e: 'delete', node: FileNode): void
  (e: 'search', term: string): void
}>()

const search = ref(props.searchTerm ?? '')
const treeWrapperRef = ref<HTMLDivElement | null>(null)
watch(
  () => props.searchTerm,
  (value) => {
    search.value = value ?? ''
  }
)

watch(search, (value) => {
  emit('search', value)
})

const filteredNodes = computed(() => {
  if (!search.value) return props.nodes
  const term = search.value.toLowerCase()

  const filterRecursive = (node: FileNode): FileNode | null => {
    const matches = node.name.toLowerCase().includes(term)
    const children = node.children
      ?.map((child) => filterRecursive(child))
      .filter((child): child is FileNode => Boolean(child))

    if (matches || (children && children.length > 0)) {
      return {
        ...node,
        children,
      }
    }
    return null
  }

  return props.nodes
    .map((node) => filterRecursive(node))
    .filter((node): node is FileNode => Boolean(node))
})

const emptyMessage = computed(() =>
  props.rootPath ? 'ファイルが見つかりません' : 'ルートディレクトリを設定してください'
)

function handleCreateFile() {
  emit('create-file', props.rootPath)
}

function handleCreateDirectory() {
  emit('create-directory', props.rootPath)
}

function focusTreeWrapper() {
  requestAnimationFrame(() => {
    treeWrapperRef.value?.focus()
  })
}

function handleSelect(node: FileNode) {
  emit('select', node)
  focusTreeWrapper()
}
</script>

<template>
  <v-card class="file-tree-panel" elevation="2">
    <v-toolbar density="compact" color="transparent" class="px-2">
      <v-toolbar-title class="text-subtitle-1">
        ファイルツリー
      </v-toolbar-title>
      <v-chip size="x-small" variant="text">
        {{ rootPath || '未設定' }}
      </v-chip>
      <v-spacer />
      <v-btn icon="mdi-refresh" variant="text" @click="emit('refresh')" />
    </v-toolbar>

    <div class="actions px-3 pb-2">
      <v-btn
        size="small"
        variant="outlined"
        prepend-icon="mdi-file-plus"
        @click="handleCreateFile"
      >
        ファイル
      </v-btn>
      <v-btn
        size="small"
        variant="outlined"
        prepend-icon="mdi-folder-plus"
        @click="handleCreateDirectory"
      >
        ディレクトリ
      </v-btn>
    </div>

    <div class="px-3 pb-2">
      <v-text-field
        v-model="search"
        density="compact"
        variant="outlined"
        hide-details
        placeholder="ファイル検索"
        prepend-inner-icon="mdi-magnify"
        clearable
      />
    </div>

    <div class="tree-scroll">
      <v-progress-linear v-if="loading" indeterminate color="primary" height="2" />
      <div
        v-else
        class="tree-wrapper"
        ref="treeWrapperRef"
        tabindex="-1"
        @mousedown="focusTreeWrapper"
      >
        <file-tree-item
          v-for="node in filteredNodes"
          :key="node.id"
          :node="node"
          :depth="0"
          :expanded-ids="expandedIds"
          :selected-id="selectedId"
          :meta-map="meta"
          @toggle="emit('toggle', $event)"
          @select="handleSelect"
          @open="emit('open', $event)"
          @rename="emit('rename', $event)"
          @delete="emit('delete', $event)"
        />
        <div v-if="!filteredNodes.length" class="empty">
          {{ emptyMessage }}
        </div>
      </div>
    </div>
  </v-card>
</template>

<style scoped>
.file-tree-panel {
  height: 100%;
  display: flex;
  flex-direction: column;
}

.actions {
  display: flex;
  gap: 8px;
}

.tree-scroll {
  flex: 1;
  overflow: hidden;
  display: flex;
  flex-direction: column;
}

.tree-wrapper {
  flex: 1;
  overflow-y: auto;
  padding-bottom: 8px;
  outline: none;
}

.empty {
  text-align: center;
  color: rgba(255, 255, 255, 0.4);
  padding: 16px 0;
  font-size: 0.9rem;
}
</style>
