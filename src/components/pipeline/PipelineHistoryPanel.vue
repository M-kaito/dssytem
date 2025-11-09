<script setup lang="ts">
import { computed } from 'vue'
import type { PipelineHistoryEntry, PipelineArtifact, RecordedStepPayload } from '@/types/pipeline'

const props = defineProps<{
  entries: PipelineHistoryEntry[]
  loading?: boolean
  error?: string | null
}>()

const emit = defineEmits<{
  (e: 'refresh'): void
  (e: 'insert-step', step: RecordedStepPayload): void
}>()

const hasEntries = computed(() => props.entries?.length > 0)

function formatTimestamp(ts?: number) {
  if (!ts) return '-'
  const date = new Date(ts)
  if (Number.isNaN(date.getTime())) return '-'
  return new Intl.DateTimeFormat('ja-JP', {
    year: 'numeric',
    month: '2-digit',
    day: '2-digit',
    hour: '2-digit',
    minute: '2-digit',
    second: '2-digit',
  }).format(date)
}

function describeArtifacts(artifacts?: PipelineArtifact[] | null) {
  if (!artifacts?.length) return []
  return artifacts.map((artifact) => artifact.label || artifact.id)
}

function formatParams(step: RecordedStepPayload) {
  try {
    return JSON.stringify(step.params ?? {}, null, 2)
  } catch {
    return String(step.params ?? '')
  }
}

function stepTitle(step: RecordedStepPayload, index: number) {
  if (step.name) return `${index + 1}. ${step.name}`
  return `${index + 1}. ${step.type}`
}

function timelineColor(step: RecordedStepPayload) {
  if (step.type === 'export_file') return 'primary'
  return 'secondary'
}

function handleInsert(step: RecordedStepPayload) {
  emit('insert-step', step)
}
</script>

<template>
  <div class="history-panel">
    <div class="history-panel__header">
      <div>
        <div class="history-panel__title">設定履歴</div>
        <div class="history-panel__subtitle">
          record_step で保存されたパイプライン手順を確認できます
        </div>
      </div>
      <v-btn
        size="small"
        variant="outlined"
        prepend-icon="mdi-refresh"
        :loading="loading"
        @click="emit('refresh')"
      >
        再読み込み
      </v-btn>
    </div>

    <v-alert
      v-if="error"
      type="error"
      variant="tonal"
      class="mb-3"
    >
      {{ error }}
    </v-alert>

    <v-skeleton-loader
      v-if="loading"
      type="list-item-three-line@3"
      class="mt-2"
    />

    <template v-else>
      <v-alert
        v-if="!hasEntries"
        type="info"
        variant="tonal"
        density="comfortable"
      >
        まだ履歴ファイルがありません。ステップを追加して history/ に記録しましょう。
      </v-alert>

      <v-expansion-panels
        v-else
        multiple
        class="history-panel__list"
      >
        <v-expansion-panel
          v-for="entry in entries"
          :key="entry.sessionId"
        >
          <v-expansion-panel-title>
            <div class="history-entry__title">
              <div class="history-entry__name">
                {{ entry.sessionId }}
              </div>
              <div class="history-entry__meta">
                {{ entry.stepCount }} ステップ / 最終更新: {{ entry.updatedAtLabel }}
              </div>
            </div>
          </v-expansion-panel-title>
          <v-expansion-panel-text>
            <div class="history-entry__details">
              <div><strong>エディタ:</strong> {{ entry.editorFile }}</div>
              <div><strong>ファイル:</strong> {{ entry.fileName }}</div>
              <div><strong>作成:</strong> {{ entry.createdAtLabel }}</div>
            </div>
            <v-divider class="my-3" />
            <v-timeline density="compact" align="start">
              <v-timeline-item
                v-for="(step, index) in entry.steps"
                :key="`${entry.sessionId}-${index}`"
                :dot-color="timelineColor(step)"
                size="small"
              >
                <div class="history-step">
                  <div class="history-step__headline">
                    <div>
                      <div class="history-step__title">{{ stepTitle(step, index) }}</div>
                      <div class="history-step__timestamp">
                        {{ formatTimestamp(step.ts) }} / {{ step.type }}
                      </div>
                    </div>
                    <v-btn
                      size="x-small"
                      variant="text"
                      prepend-icon="mdi-plus"
                      @click.stop="handleInsert(step)"
                    >
                      パイプラインに追加
                    </v-btn>
                  </div>
                  <div v-if="step.tags?.length" class="history-step__chips">
                    <v-chip
                      v-for="tag in step.tags"
                      :key="tag"
                      size="x-small"
                      variant="outlined"
                      color="primary"
                    >
                      #{{ tag }}
                    </v-chip>
                  </div>
                  <div v-if="step.inputs?.length" class="history-step__chips">
                    <span class="history-step__label">入力:</span>
                    <v-chip
                      v-for="input in step.inputs"
                      :key="input"
                      size="x-small"
                      variant="tonal"
                    >
                      {{ input }}
                    </v-chip>
                  </div>
                  <div v-if="describeArtifacts(step.outputs).length" class="history-step__chips">
                    <span class="history-step__label">出力:</span>
                    <v-chip
                      v-for="artifact in describeArtifacts(step.outputs)"
                      :key="artifact"
                      size="x-small"
                      color="success"
                      variant="flat"
                    >
                      {{ artifact }}
                    </v-chip>
                  </div>
                  <div v-if="step.meta?.notes" class="history-step__notes">
                    {{ step.meta?.notes }}
                  </div>
                  <pre class="history-step__params">
{{ formatParams(step) }}
                  </pre>
                </div>
              </v-timeline-item>
            </v-timeline>
          </v-expansion-panel-text>
        </v-expansion-panel>
      </v-expansion-panels>
    </template>
  </div>
</template>

<style scoped>
.history-panel {
  display: flex;
  flex-direction: column;
  height: 100%;
  overflow: hidden;
}

.history-panel__header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.history-panel__title {
  font-weight: 600;
}

.history-panel__subtitle {
  font-size: 0.85rem;
  color: rgba(0, 0, 0, 0.6);
}

.history-panel__list {
  overflow-y: auto;
  flex: 1;
}

.history-entry__title {
  display: flex;
  flex-direction: column;
}

.history-entry__name {
  font-weight: 600;
}

.history-entry__meta {
  font-size: 0.8rem;
  color: rgba(0, 0, 0, 0.6);
}

.history-entry__details {
  display: flex;
  flex-direction: column;
  gap: 4px;
  font-size: 0.85rem;
  color: rgba(0, 0, 0, 0.75);
}

.history-step {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.history-step__headline {
  display: flex;
  justify-content: space-between;
  gap: 12px;
}

.history-step__title {
  font-weight: 600;
}

.history-step__timestamp {
  font-size: 0.8rem;
  color: rgba(0, 0, 0, 0.6);
}

.history-step__chips {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
  align-items: center;
}

.history-step__label {
  font-size: 0.75rem;
  color: rgba(0, 0, 0, 0.6);
}

.history-step__notes {
  font-size: 0.85rem;
  padding: 6px 8px;
  border-left: 3px solid rgba(0, 0, 0, 0.15);
  background: rgba(0, 0, 0, 0.04);
}

.history-step__params {
  background: rgba(0, 0, 0, 0.04);
  border-radius: 6px;
  padding: 8px;
  font-size: 0.75rem;
  line-height: 1.3;
  max-height: 220px;
  overflow: auto;
}
</style>
