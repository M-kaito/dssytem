<script setup lang="ts">
import { computed } from 'vue'
import type { PipelineResult, PipelineStep } from '@/types/pipeline'

const props = defineProps<{
  result: PipelineResult | null
}>()

const emit = defineEmits<{
  (e: 'insert-step', step: Omit<PipelineStep, 'id'>): void
}>()

const quickSteps: Array<{
  label: string
  description: string
  step: Omit<PipelineStep, 'id'>
}> = [
  {
    label: 'インプット定義',
    description: '参照する入力ファイルをまとめます',
    step: {
      type: 'input_collect',
      enabled: true,
      inputs: [''],
      outputs: [
        {
          id: 'input_collect.output',
          slot: 'default',
          label: 'Input Snapshot',
        },
      ],
      meta: {
        input: {
          mode: 'project',
          path: '',
        },
      },
      params: {},
    },
  },
  {
    label: '正規表現置換',
    description: 'pattern を replacement に置換',
    step: {
      type: 'regex_replace',
      enabled: true,
      params: {
        pattern: '(\\d+)',
        replacement: '#$1',
      },
    },
  },
  {
    label: 'Trim',
    description: '前後の空白を除去',
    step: {
      type: 'trim',
      enabled: true,
      params: {
        mode: 'both',
      },
    },
  },
  {
    label: '大文字変換',
    description: 'テキスト全体を大文字に変換',
    step: {
      type: 'case_convert',
      enabled: true,
      params: {
        mode: 'upper',
      },
    },
  },
]

const hasResult = computed(() => Boolean(props.result))
</script>

<template>
  <v-card class="preview-panel" elevation="2">
    <v-toolbar density="compact" color="transparent">
      <v-toolbar-title class="text-subtitle-1">
        プレビュー
      </v-toolbar-title>
      <v-chip
        v-if="hasResult"
        color="success"
        size="x-small"
        variant="flat"
      >
        最新の結果を表示中
      </v-chip>
    </v-toolbar>

    <div class="quick-steps px-4 pb-3">
      <small class="text-caption text-medium-emphasis">
        よく使うステップ
      </small>
      <v-chip-group column>
        <v-chip
          v-for="template in quickSteps"
          :key="template.label"
          size="small"
          variant="outlined"
          prepend-icon="mdi-plus"
          @click="emit('insert-step', template.step)"
        >
          {{ template.label }}
        </v-chip>
      </v-chip-group>
    </div>

    <v-divider></v-divider>

    <div class="preview-output">
      <div class="output-header">
        <strong>出力結果</strong>
        <span class="text-caption">
          {{ hasResult ? '最新の実行結果' : 'まだ実行されていません' }}
        </span>
      </div>
      <pre v-if="hasResult" class="output-block">
{{ result?.output }}
      </pre>
      <div v-else class="empty-state">
        ここにパイプライン結果が表示されます
      </div>
    </div>

    <div v-if="result?.logs?.length" class="logs px-4 pb-4">
      <strong class="text-subtitle-2">ステップログ</strong>
      <v-timeline density="compact">
        <v-timeline-item
          v-for="log in result?.logs"
          :key="log.stepIndex"
          :color="log.success ? 'success' : 'error'"
          size="small"
        >
          <div class="d-flex justify-space-between">
            <span>
              Step {{ log.stepIndex + 1 }}: {{ log.stepType }}
            </span>
            <span class="text-caption">
              {{ log.durationMs }}ms
            </span>
          </div>
          <div class="text-caption">
            {{ log.message || (log.success ? 'OK' : log.error) }}
          </div>
        </v-timeline-item>
      </v-timeline>
    </div>
  </v-card>
</template>

<style scoped>
.preview-panel {
  height: 100%;
  display: flex;
  flex-direction: column;
}

.quick-steps {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.preview-output {
  flex: 1;
  padding: 16px;
  overflow: auto;
}

.output-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 8px;
}

.output-block {
  background: rgba(0, 0, 0, 0.35);
  border-radius: 8px;
  padding: 12px;
  overflow-x: auto;
  max-height: 260px;
  white-space: pre-wrap;
}

.empty-state {
  text-align: center;
  color: rgba(255, 255, 255, 0.5);
  padding: 24px;
}

.logs {
  max-height: 200px;
  overflow-y: auto;
}
</style>
