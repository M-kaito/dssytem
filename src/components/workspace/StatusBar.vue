<script setup lang="ts">
import type { OpenedTab } from '@/types/file'

defineProps<{
  activeTab: OpenedTab | null
}>()
</script>

<template>
  <div class="status-bar" v-if="activeTab">
    <span class="path">
      <v-icon size="16" class="me-1">mdi-file-outline</v-icon>
      {{ activeTab.path }}
    </span>
    <span class="status-chip" :class="{ dirty: !activeTab.saved }">
      {{ activeTab.saved ? '保存済み' : '未保存' }}
    </span>
    <span class="status-chip">
      {{ activeTab.language }}
    </span>
    <span v-if="activeTab.cursor" class="status-chip">
      行 {{ activeTab.cursor.lineNumber }} : 桁 {{ activeTab.cursor.column }}
    </span>
  </div>
  <div v-else class="status-bar empty">
    ファイルが開かれていません
  </div>
</template>

<style scoped>
@keyframes statusFade {
  from {
    opacity: 0;
    transform: translateY(4px);
  }
  to {
    opacity: 1;
    transform: translateY(0);
  }
}

.status-bar {
  display: flex;
  align-items: center;
  gap: 12px;
  font-size: 0.85rem;
  padding: 6px 12px;
  background: rgba(0, 0, 0, 0.25);
  border-radius: 6px;
  width: 100%;
  min-height: 40px;
  animation: statusFade 0.15s ease;
}

.path {
  flex: 1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  display: flex;
  align-items: center;
}

.status-chip {
  background: rgba(255, 255, 255, 0.08);
  padding: 2px 10px;
  border-radius: 12px;
}

.status-chip.dirty {
  background: rgba(255, 152, 0, 0.2);
}

.empty {
  justify-content: center;
  color: rgba(255, 255, 255, 0.6);
}
</style>
