<script setup lang="ts">
import { computed } from 'vue'
import type { FileNode, FileTreeMeta } from '@/types/file'

defineOptions({ name: 'FileTreeItem' })

const props = defineProps<{
  node: FileNode
  depth: number
  expandedIds: string[]
  selectedId: string | null
  metaMap?: Record<string, FileTreeMeta>
}>()

const emit = defineEmits<{
  (e: 'toggle', node: FileNode): void
  (e: 'select', node: FileNode): void
  (e: 'open', node: FileNode): void
  (e: 'rename', node: FileNode): void
  (e: 'delete', node: FileNode): void
}>()

const isExpanded = computed(() => props.expandedIds.includes(props.node.id))
const isSelected = computed(() => props.selectedId === props.node.id)
const isDirectory = computed(() => props.node.kind === 'dir')
const meta = computed(() => props.metaMap?.[props.node.id])

function handleRowClick() {
  emit('select', props.node)
  if (props.node.kind === 'file') {
    emit('open', props.node)
  } else {
    emit('toggle', props.node)
  }
}

function handleIconClick(event: MouseEvent) {
  event.stopPropagation()
  emit('toggle', props.node)
}
</script>

<template>
  <div class="file-tree-item">
    <div
      class="item-row"
      :class="{ selected: isSelected }"
      :style="{ paddingLeft: `${depth * 16}px` }"
      @click="handleRowClick"
    >
      <button
        v-if="isDirectory"
        class="toggle-btn"
        type="button"
        @click="handleIconClick"
      >
        <v-progress-circular
          v-if="meta?.isLoading"
          indeterminate
          size="14"
          width="2"
        />
        <v-icon v-else size="18">
          {{ isExpanded ? 'mdi-chevron-down' : 'mdi-chevron-right' }}
        </v-icon>
      </button>
      <span class="spacer" v-else></span>
      <v-icon size="18" class="me-2">
        {{ isDirectory ? 'mdi-folder' : 'mdi-file-code' }}
      </v-icon>
      <span class="name">{{ node.name }}</span>
      <div class="actions">
        <v-btn
          size="x-small"
          variant="text"
          icon="mdi-pencil"
          @click.stop="emit('rename', node)"
        />
        <v-btn
          size="x-small"
          variant="text"
          icon="mdi-delete"
          @click.stop="emit('delete', node)"
        />
      </div>
    </div>
    <transition-group name="tree">
      <file-tree-item
        v-if="isExpanded && node.children && node.children.length"
        v-for="child in node.children"
        :key="child.id"
        :node="child"
        :depth="depth + 1"
        :expanded-ids="expandedIds"
        :selected-id="selectedId"
        @toggle="emit('toggle', $event)"
        @select="emit('select', $event)"
        @open="emit('open', $event)"
        @rename="emit('rename', $event)"
        @delete="emit('delete', $event)"
      />
    </transition-group>
  </div>
</template>

<style scoped>
.file-tree-item {
  width: 100%;
}

.item-row {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 0.9rem;
  line-height: 1.6;
  border-radius: 4px;
  cursor: pointer;
  padding: 2px 4px;
  border-left: 2px solid transparent;
  transition: background-color 0.15s ease, color 0.15s ease, border-color 0.15s ease;
}

.item-row:hover,
.item-row.selected {
  background-color: rgba(255, 255, 255, 0.08);
}

.item-row.selected {
  background-color: rgba(66, 165, 245, 0.16);
  border-left-color: rgba(66, 165, 245, 0.85);
  color: inherit;
}

.toggle-btn {
  border: none;
  background: transparent;
  padding: 0;
  display: flex;
  align-items: center;
  cursor: pointer;
  color: inherit;
}

.spacer {
  width: 18px;
}

.actions {
  margin-left: auto;
  display: flex;
  gap: 4px;
  opacity: 0;
  transition: opacity 0.2s;
}

.item-row:hover .actions,
.item-row.selected .actions {
  opacity: 1;
}

.name {
  flex: 1;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.tree-enter-active,
.tree-leave-active {
  transition: all 0.15s ease;
}

.tree-enter-from,
.tree-leave-to {
  opacity: 0;
  transform: translateY(-2px);
}
</style>
