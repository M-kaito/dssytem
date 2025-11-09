<script setup lang="ts">
import type { PipelineStep } from '@/types/pipeline'

defineProps<{
  steps: PipelineStep[]
  running?: boolean
  currentStepIndex?: number
}>()

const emit = defineEmits<{
  (e: 'add-step'): void
  (e: 'execute'): void
  (e: 'execute-step', stepId: string): void
  (e: 'toggle-step', payload: { stepId: string; enabled: boolean }): void
  (e: 'move-up', stepId: string): void
  (e: 'move-down', stepId: string): void
  (e: 'remove-step', stepId: string): void
  (e: 'reset'): void
  (e: 'inspect-step', stepId: string): void
}>()

function toggleStep(step: PipelineStep) {
  emit('toggle-step', { stepId: step.id, enabled: !step.enabled })
}

function inspect(step: PipelineStep) {
  emit('inspect-step', step.id)
}
</script>

<template>
  <v-card class="pipeline-panel" elevation="2">
    <v-toolbar density="compact" color="transparent">
      <v-toolbar-title class="text-subtitle-1">
        パイプライン
      </v-toolbar-title>
      <v-spacer />
      <v-btn
        size="small"
        variant="outlined"
        prepend-icon="mdi-plus"
        @click="emit('add-step')"
      >
        ステップ追加
      </v-btn>
      <v-btn
        size="small"
        color="secondary"
        class="mx-2"
        :loading="running"
        prepend-icon="mdi-play"
        @click="emit('execute')"
      >
        全実行
      </v-btn>
      <v-btn
        size="small"
        variant="text"
        prepend-icon="mdi-refresh"
        @click="emit('reset')"
      >
        リセット
      </v-btn>
    </v-toolbar>

    <div v-if="!steps.length" class="empty-state">
      ステップが未登録です。左のプレビューから追加してください。
    </div>

    <v-list v-else lines="one" class="pipeline-list">
      <v-list-item
        v-for="(step, index) in steps"
        :key="step.id"
        class="pipeline-item"
        @click="inspect(step)"
      >
        <template #prepend>
          <v-checkbox
            :model-value="step.enabled"
            hide-details
            density="compact"
            @click.stop
            @update:model-value="toggleStep(step)"
          />
        </template>
        <v-list-item-title>
          <strong>Step {{ index + 1 }}:</strong>
          {{ step.type }}
        </v-list-item-title>
        <v-list-item-subtitle>
          {{ Object.keys(step.params).length ? JSON.stringify(step.params) : 'パラメータ未設定' }}
        </v-list-item-subtitle>
        <template #append>
          <div class="item-actions">
            <v-btn
              icon="mdi-play-circle"
              variant="text"
              size="small"
              :disabled="!step.enabled"
              @click.stop="emit('execute-step', step.id)"
            />
            <v-btn
              icon="mdi-arrow-up"
              variant="text"
              size="small"
              @click.stop="emit('move-up', step.id)"
            />
            <v-btn
              icon="mdi-arrow-down"
              variant="text"
              size="small"
              @click.stop="emit('move-down', step.id)"
            />
            <v-btn
              icon="mdi-delete"
              color="error"
              variant="text"
              size="small"
              @click.stop="emit('remove-step', step.id)"
            />
          </div>
        </template>
      </v-list-item>
    </v-list>
  </v-card>
</template>

<style scoped>
.pipeline-panel {
  height: 100%;
  display: flex;
  flex-direction: column;
}

.empty-state {
  flex: 1;
  text-align: center;
  padding: 24px;
  color: rgba(255, 255, 255, 0.5);
}

.pipeline-list {
  flex: 1;
  overflow-y: auto;
}

.pipeline-item {
  border-bottom: 1px solid rgba(255, 255, 255, 0.08);
}

.item-actions {
  display: flex;
  gap: 4px;
}
</style>
