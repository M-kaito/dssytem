<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import { useAppStore } from '@/stores/app'
import type { RegexTableRow } from '@/utils/regexTable'
import { parseRegexTableText } from '@/utils/regexTable'

type RegexTableMode = 'manual' | 'csv'
type TableField = 'pattern' | 'replacement'

interface Props {
  modelValue: boolean
  mode: RegexTableMode
  initialRows: RegexTableRow[]
  sourceLabel?: string
}

const props = withDefaults(defineProps<Props>(), {
  mode: 'manual',
  initialRows: () => [],
  sourceLabel: undefined,
})

const emit = defineEmits<{
  (e: 'update:modelValue', value: boolean): void
  (e: 'submit', payload: { rows: RegexTableRow[]; options: { caseInsensitive: boolean; multiline: boolean } }): void
  (e: 'close'): void
}>()

const appStore = useAppStore()

type InternalRow = RegexTableRow & { id: string }

const rows = ref<InternalRow[]>([])
const caseInsensitive = ref(false)
const multiline = ref(false)
const fileInputRef = ref<HTMLInputElement | null>(null)
const tableRowsRef = ref<HTMLDivElement | null>(null)

const dialogModel = computed({
  get: () => props.modelValue,
  set: (value: boolean) => emit('update:modelValue', value),
})

const modeLabel = computed(() =>
  props.mode === 'csv' ? 'CSV読み込みモード' : '手動テーブルモード'
)

const canSubmit = computed(() => rows.value.some((row) => row.pattern.trim().length > 0))

function generateRowId() {
  return `regex-row-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`
}

function toInternalRow(row?: RegexTableRow): InternalRow {
  return {
    id: generateRowId(),
    pattern: row?.pattern ?? '',
    replacement: row?.replacement ?? '',
  }
}

function syncRowsFromProps(options?: { focus?: boolean }) {
  const base = props.initialRows?.length
    ? props.initialRows
    : [{ pattern: '', replacement: '' }]
  rows.value = base.map((row) => toInternalRow(row))
  caseInsensitive.value = false
  multiline.value = false
  if (options?.focus) {
    nextTick(() => focusCell(0, 'pattern'))
  }
}

watch(
  () => props.modelValue,
  (open) => {
    if (open) {
      syncRowsFromProps({ focus: true })
    }
  }
)

watch(
  () => props.initialRows,
  (next) => {
    if (!props.modelValue) return
    const payload =
      next && next.length ? next : [{ pattern: '', replacement: '' }]
    rows.value = payload.map((row) => toInternalRow(row))
  }
)

function handleClose() {
  emit('update:modelValue', false)
  emit('close')
}

function addRow(afterIndex?: number, focusField: TableField = 'pattern') {
  const insertIndex =
    typeof afterIndex === 'number' && afterIndex >= 0 && afterIndex < rows.value.length
      ? afterIndex + 1
      : rows.value.length
  rows.value.splice(insertIndex, 0, toInternalRow())
  nextTick(() => focusCell(insertIndex, focusField))
}

function removeRow(index: number) {
  rows.value.splice(index, 1)
  if (!rows.value.length) {
    rows.value.push(toInternalRow())
  }
}

function updateRow(index: number, field: TableField, value: string) {
  rows.value[index][field] = value
}

function focusCell(rowIndex: number, field: TableField) {
  nextTick(() => {
    const wrapper = tableRowsRef.value
    if (!wrapper) return
    const rowElements = wrapper.querySelectorAll<HTMLDivElement>('.table-row')
    const targetRow = rowElements[rowIndex]
    if (!targetRow) return
    const selector = `textarea[data-field="${field}"]`
    const textarea = targetRow.querySelector<HTMLTextAreaElement>(selector)
    textarea?.focus()
  })
}

function handleCellKeydown(event: KeyboardEvent, rowIndex: number, field: TableField) {
  if (
    event.key !== 'Enter' ||
    event.shiftKey ||
    event.metaKey ||
    event.ctrlKey ||
    event.altKey ||
    event.isComposing
  ) {
    return
  }
  const textarea = event.target as HTMLTextAreaElement
  const atEnd =
    textarea.selectionStart === textarea.selectionEnd &&
    textarea.selectionEnd === textarea.value.length
  if (!atEnd) return
  event.preventDefault()
  addRow(rowIndex, field)
}

function handleFileImport(event: Event) {
  const input = event.target as HTMLInputElement
  const file = input.files?.[0]
  input.value = ''
  if (!file) return
  file
    .text()
    .then((text) => {
      const parsed = parseRegexTableText(text)
      if (!parsed.length) {
        appStore.addNotification({
          type: 'warning',
          message: 'CSV/TSV から読み込めるデータが見つかりませんでした',
          duration: 3000,
        })
        return
      }
      rows.value = parsed.map((row) => toInternalRow(row))
      nextTick(() => focusCell(0, 'pattern'))
    })
    .catch((error) => {
      appStore.addNotification({
        type: 'error',
        message: `CSV/TSV の読み込みに失敗しました: ${error}`,
        duration: 4000,
      })
    })
}

function exportTable() {
  const lines = rows.value
    .filter((row) => row.pattern.trim().length || row.replacement.trim().length)
    .map((row) => `${row.pattern}\t${row.replacement}`)

  if (!lines.length) {
    appStore.addNotification({
      type: 'info',
      message: '保存できる行がありません。パターンを入力してください。',
      duration: 2500,
    })
    return
  }

  const blob = new Blob([lines.join('\n')], { type: 'text/tab-separated-values;charset=utf-8' })
  const url = URL.createObjectURL(blob)
  const anchor = document.createElement('a')
  anchor.href = url
  anchor.download = `regex_table_${new Date().toISOString().replace(/[:.]/g, '-')}.tsv`
  document.body.appendChild(anchor)
  anchor.click()
  document.body.removeChild(anchor)
  URL.revokeObjectURL(url)
  appStore.addNotification({
    type: 'success',
    message: 'テーブルを TSV ファイルとして保存しました',
    duration: 2500,
  })
}

function handleSubmit() {
  if (!canSubmit.value) {
    appStore.addNotification({
      type: 'warning',
      message: 'パターンを1件以上入力してください',
      duration: 2500,
    })
    return
  }
  const payloadRows: RegexTableRow[] = rows.value.map((row) => ({
    pattern: row.pattern,
    replacement: row.replacement,
  }))
  emit('submit', {
    rows: payloadRows,
    options: {
      caseInsensitive: caseInsensitive.value,
      multiline: multiline.value,
    },
  })
}
</script>

<template>
  <v-dialog
    v-model="dialogModel"
    max-width="960"
    scrollable
    persistent
  >
    <v-card>
      <v-card-title class="d-flex align-center justify-space-between">
        <div>
          <div class="text-h6 mb-1">正規表現マッピング表の編集</div>
          <div class="text-caption text-medium-emphasis">
            {{ modeLabel }}
            <template v-if="sourceLabel">
              ・呼び出し元: {{ sourceLabel }}
            </template>
          </div>
        </div>
        <v-btn icon="mdi-close" variant="text" @click="handleClose" />
      </v-card-title>

      <v-divider />

      <v-card-text>
        <div class="table-toolbar">
          <v-chip
            color="primary"
            variant="flat"
            size="small"
          >
            {{ rows.length }} 行
          </v-chip>
          <v-spacer />
          <v-btn
            size="small"
            variant="text"
            prepend-icon="mdi-plus"
            @click="addRow()"
          >
            行を追加
          </v-btn>
          <v-btn
            size="small"
            variant="text"
            prepend-icon="mdi-file-import"
            @click="fileInputRef?.click()"
          >
            CSV/TSV読込
          </v-btn>
          <v-btn
            size="small"
            variant="text"
            prepend-icon="mdi-content-save"
            @click="exportTable"
          >
            テーブル保存
          </v-btn>
          <input
            ref="fileInputRef"
            class="d-none"
            type="file"
            accept=".csv,.tsv,.txt"
            @change="handleFileImport"
          />
        </div>

        <div class="table-head">
          <div class="head-index">#</div>
          <div>検索パターン（正規表現）</div>
          <div>置換後テキスト</div>
          <div class="head-actions"></div>
        </div>

        <div class="table-rows" ref="tableRowsRef">
          <div
            v-for="(row, index) in rows"
            :key="row.id"
            class="table-row"
          >
            <div class="row-index">{{ index + 1 }}</div>
            <textarea
              class="table-cell"
              :value="row.pattern"
              data-field="pattern"
              placeholder="例: (foo)(\\d+)"
              spellcheck="false"
              @input="(e) => updateRow(index, 'pattern', (e.target as HTMLTextAreaElement).value)"
              @keydown="handleCellKeydown($event, index, 'pattern')"
            ></textarea>
            <textarea
              class="table-cell"
              :value="row.replacement"
              data-field="replacement"
              placeholder="例: bar-$2"
              spellcheck="false"
              @input="(e) =>
                updateRow(index, 'replacement', (e.target as HTMLTextAreaElement).value)"
              @keydown="handleCellKeydown($event, index, 'replacement')"
            ></textarea>
            <div class="row-actions">
              <v-btn
                icon="mdi-close"
                size="small"
                variant="text"
                color="error"
                @click="removeRow(index)"
              />
            </div>
          </div>
        </div>

        <div class="option-row">
          <v-checkbox
            v-model="caseInsensitive"
            density="compact"
            label="大文字小文字を区別しない (/i)"
            hide-details
          />
          <v-checkbox
            v-model="multiline"
            density="compact"
            label="複数行モード (/m)"
            hide-details
          />
        </div>
      </v-card-text>

      <v-divider />

      <v-card-actions class="justify-end">
        <v-btn variant="text" @click="handleClose">
          キャンセル
        </v-btn>
        <v-btn
          color="primary"
          :disabled="!canSubmit"
          @click="handleSubmit"
        >
          ステップに追加
        </v-btn>
      </v-card-actions>
    </v-card>
  </v-dialog>
</template>

<style scoped>
.table-toolbar {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-bottom: 12px;
}

.table-head {
  display: grid;
  grid-template-columns: 40px 1fr 1fr 40px;
  gap: 8px;
  padding: 8px 12px;
  border-radius: 8px;
  background: rgba(0, 0, 0, 0.04);
  font-size: 0.82rem;
  font-weight: 600;
  color: rgba(0, 0, 0, 0.6);
}

.table-rows {
  max-height: 360px;
  overflow-y: auto;
  border: 1px solid rgba(0, 0, 0, 0.08);
  border-radius: 8px;
  margin-bottom: 16px;
}

.table-row {
  display: grid;
  grid-template-columns: 40px 1fr 1fr 40px;
  gap: 8px;
  padding: 8px 12px;
  border-bottom: 1px solid rgba(0, 0, 0, 0.04);
}

.table-row:last-child {
  border-bottom: none;
}

.row-index {
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 0.85rem;
  font-weight: 600;
  color: rgba(0, 0, 0, 0.55);
}

.table-cell {
  width: 100%;
  min-height: 64px;
  border: 1px solid rgba(0, 0, 0, 0.1);
  border-radius: 6px;
  padding: 8px;
  resize: vertical;
  font-family: 'JetBrains Mono', 'Fira Code', Consolas, monospace;
  font-size: 0.9rem;
}

.table-cell:focus {
  outline: 2px solid rgba(33, 150, 243, 0.5);
}

.row-actions {
  display: flex;
  align-items: center;
  justify-content: center;
}

.option-row {
  display: flex;
  gap: 16px;
  flex-wrap: wrap;
}
</style>
