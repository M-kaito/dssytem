<script setup lang="ts">
import { computed, nextTick, onMounted, ref, watch } from 'vue'
import { useDebounceFn } from '@vueuse/core'
import type { OpenedTab } from '@/types/file'

const props = defineProps<{
  tabs: OpenedTab[]
  activeTabId: string | null
  busy?: boolean
}>()

const emit = defineEmits<{
  (e: 'update:activeTabId', value: string | null): void
  (e: 'change:content', payload: { tabId: string; content: string }): void
  (e: 'save', tabId: string): void
  (e: 'run', tabId: string): void
  (e: 'close', tabId: string): void
  (e: 'cursor', payload: { tabId: string; line: number; column: number }): void
}>()

const textareaRef = ref<HTMLTextAreaElement | null>(null)
const localContent = ref('')
const tableMode = ref(false)
const regexRows = ref<Array<{ pattern: string; replacement: string }>>([])
const fileInputRef = ref<HTMLInputElement | null>(null)
const tableRowsRef = ref<HTMLDivElement | null>(null)

type TableField = 'pattern' | 'replacement'

const tabsModel = computed({
  get: () => props.activeTabId,
  set: (value: string | null) => emit('update:activeTabId', value),
})

const activeTab = computed(
  () => props.tabs.find((tab) => tab.id === props.activeTabId) ?? null
)

const emitChange = useDebounceFn((tabId: string, value: string) => {
  emit('change:content', { tabId, content: value })
}, 80)

function syncFromTab(tab: OpenedTab | null) {
  localContent.value = tab?.content ?? ''
  nextTick(() => textareaRef.value?.focus())
  if (tableMode.value) {
    syncRowsFromContent()
  }
}

function syncRowsFromContent() {
  const lines = localContent.value.split(/\r?\n/)
  regexRows.value = lines
    .map((line) => {
      if (!line.trim()) return null
      const parts = line.includes('\t') ? line.split('\t') : line.split(',')
      const pattern = parts[0] ?? ''
      const replacement = parts.slice(1).join(parts.includes('\t') ? '\t' : ',') ?? ''
      return { pattern, replacement }
    })
    .filter((row): row is { pattern: string; replacement: string } => Boolean(row))
}

function syncContentFromRows() {
  const text = regexRows.value.map((row) => `${row.pattern}\t${row.replacement}`).join('\n')
  updateContent(text)
}

watch(
  activeTab,
  (tab) => {
    syncFromTab(tab)
  },
  { immediate: true }
)

watch(
  () => activeTab.value?.content,
  (value) => {
    if (value !== undefined && value !== localContent.value) {
      localContent.value = value
    }
  }
)

watch(
  () => props.tabs.length,
  () => {
    syncFromTab(activeTab.value)
  }
)

watch(
  tableMode,
  (enabled) => {
    if (enabled) {
      syncRowsFromContent()
    }
  }
)

onMounted(() => {
  textareaRef.value?.focus()
})

function handleInput(event: Event) {
  const value = (event.target as HTMLTextAreaElement).value
  localContent.value = value
  if (activeTab.value) {
    emitChange(activeTab.value.id, value)
  }
}

function handleKeydown(event: KeyboardEvent) {
  if (event.key === 'Tab') {
    event.preventDefault()
    if (event.shiftKey) {
      adjustIndent(true)
    } else {
      adjustIndent(false)
    }
  }
}

function updateContent(next: string, selectionStart?: number, selectionEnd?: number) {
  localContent.value = next
  if (activeTab.value) {
    emitChange(activeTab.value.id, next)
  }
  nextTick(() => {
    if (textareaRef.value && selectionStart !== undefined && selectionEnd !== undefined) {
      textareaRef.value.selectionStart = selectionStart
      textareaRef.value.selectionEnd = selectionEnd
      textareaRef.value.focus()
    }
  })
}

function withSelection(
  handler: (selected: string, full: string, start: number, end: number) => {
    text: string
    selectionStart: number
    selectionEnd: number
  }
) {
  const textarea = textareaRef.value
  if (!textarea || !activeTab.value) return

  const value = localContent.value
  const start = textarea.selectionStart ?? 0
  const end = textarea.selectionEnd ?? start
  const selected = value.slice(start, end)

  const result = handler(selected, value, start, end)
  updateContent(result.text, result.selectionStart, result.selectionEnd)
}

function wrapSelection(before: string, after: string) {
  withSelection((selected, value, start, end) => {
    const text = value.slice(0, start) + before + selected + after + value.slice(end)
    const cursorStart = start + before.length
    const cursorEnd = cursorStart + selected.length
    return { text, selectionStart: cursorStart, selectionEnd: cursorEnd }
  })
}

function convertSelection(transform: (text: string) => string) {
  withSelection((selected, value, start, end) => {
    const target = selected || value.slice(start, end)
    const next = transform(target)
    const text = value.slice(0, start) + next + value.slice(end)
    const cursor = start + next.length
    return { text, selectionStart: start, selectionEnd: cursor }
  })
}

function duplicateLine() {
  withSelection((selected, value, start, end) => {
    const targetStart = value.lastIndexOf('\n', start - 1) + 1
    const targetEnd = value.indexOf('\n', end)
    const lineEnd = targetEnd === -1 ? value.length : targetEnd
    const line = value.slice(targetStart, lineEnd)
    const insertionPoint = lineEnd
    const text =
      value.slice(0, insertionPoint) + '\n' + (selected || line) + value.slice(insertionPoint)
    const cursor = insertionPoint + 1 + (selected || line).length
    return { text, selectionStart: insertionPoint + 1, selectionEnd: cursor }
  })
}

function wrapWithTag() {
  const tag = window.prompt('タグ名を入力してください (例: span)', 'span')
  if (!tag) return
  wrapSelection(`<${tag}>`, `</${tag}>`)
}

function wrapBold() {
  wrapSelection('**', '**')
}

function wrapInlineCode() {
  wrapSelection('`', '`')
}

function insertTimestamp() {
  const stamp = new Date().toISOString()
  withSelection((_selected, value, start, end) => {
    const text = value.slice(0, start) + stamp + value.slice(end)
    const cursor = start + stamp.length
    return { text, selectionStart: cursor, selectionEnd: cursor }
  })
}

function toggleComment() {
  withSelection((selected, value, start, end) => {
    const wrapped = selected.startsWith('<!--') && selected.endsWith('-->')
    if (wrapped) {
      const inner = selected.slice(4, -3)
      const text = value.slice(0, start) + inner + value.slice(end)
      const cursorStart = start
      const cursorEnd = start + inner.length
      return { text, selectionStart: cursorStart, selectionEnd: cursorEnd }
    }
    const text = value.slice(0, start) + `<!--${selected}-->` + value.slice(end)
    return { text, selectionStart: start + 4, selectionEnd: start + 4 + selected.length }
  })
}

function applyList(prefix: string) {
  withSelection((selected, value, start, end) => {
    const block = selected || value.slice(start, end)
    const lines = block.split('\n').map((line) => (line ? `${prefix} ${line}` : prefix))
    const text = value.slice(0, start) + lines.join('\n') + value.slice(end)
    const cursorEnd = start + lines.join('\n').length
    return { text, selectionStart: start, selectionEnd: cursorEnd }
  })
}

function adjustIndent(reverse: boolean) {
  const textarea = textareaRef.value
  if (!textarea) return
  const value = localContent.value
  const start = textarea.selectionStart ?? 0
  const end = textarea.selectionEnd ?? start

  if (start === end) {
    if (reverse) {
      const offset = Math.min(2, start - value.lastIndexOf('\n', start - 1) - 1)
      const text = value.slice(0, start - offset) + value.slice(start)
      updateContent(text, start - offset, start - offset)
    } else {
      const text = value.slice(0, start) + '  ' + value.slice(end)
      updateContent(text, start + 2, start + 2)
    }
    return
  }

  withSelection((selected, full, selStart, selEnd) => {
    const lines = selected.split('\n')
    const transformed = lines.map((line) =>
      reverse ? line.replace(/^( {1,2}|\t)/, '') : `  ${line}`
    )
    const next = transformed.join('\n')
    const text = full.slice(0, selStart) + next + full.slice(selEnd)
    const delta = next.length - selected.length
    const cursorEnd = selEnd + delta
    return { text, selectionStart: selStart, selectionEnd: cursorEnd }
  })
}

function runActive() {
  if (activeTab.value) {
    emit('run', activeTab.value.id)
  }
}

function saveActive() {
  if (activeTab.value) {
    emit('save', activeTab.value.id)
  }
}

function closeTab(tabId: string, event?: MouseEvent) {
  event?.stopPropagation()
  emit('close', tabId)
}

function addRow(afterIndex?: number, options?: { focusField?: TableField }) {
  const insertIndex =
    typeof afterIndex === 'number' && afterIndex >= 0 && afterIndex < regexRows.value.length
      ? afterIndex + 1
      : regexRows.value.length
  regexRows.value.splice(insertIndex, 0, { pattern: '', replacement: '' })
  syncContentFromRows()
  focusTableCell(insertIndex, options?.focusField ?? 'pattern')
}

function removeRow(index: number) {
  regexRows.value.splice(index, 1)
  syncContentFromRows()
}

function updateRow(index: number, field: 'pattern' | 'replacement', value: string) {
  regexRows.value[index][field] = value
  syncContentFromRows()
}

function focusTableCell(rowIndex: number, field: TableField) {
  if (!tableMode.value) return
  nextTick(() => {
    const rowElements = tableRowsRef.value
      ? Array.from(tableRowsRef.value.querySelectorAll<HTMLDivElement>('.table-row'))
      : []
    const targetRow = rowElements[rowIndex]
    if (!targetRow) return
    const selector = `textarea[data-field="${field}"]`
    const textarea = targetRow.querySelector<HTMLTextAreaElement>(selector)
    textarea?.focus()
  })
}

function handleTableKeydown(event: KeyboardEvent, index: number, field: TableField) {
  if (
    event.key !== 'Enter' ||
    event.shiftKey ||
    event.ctrlKey ||
    event.metaKey ||
    event.altKey ||
    event.isComposing
  ) {
    return
  }

  const textarea = event.target as HTMLTextAreaElement
  const isCaretAtEnd =
    textarea.selectionStart === textarea.selectionEnd &&
    textarea.selectionEnd === textarea.value.length

  if (!isCaretAtEnd) {
    return
  }

  event.preventDefault()
  addRow(index, { focusField: field })
}

function handleFileImport(event: Event) {
  const input = event.target as HTMLInputElement
  if (!input.files || input.files.length === 0) return
  const file = input.files[0]
  const reader = new FileReader()
  reader.onload = () => {
    const text = String(reader.result ?? '')
    localContent.value = text
    syncRowsFromContent()
    if (activeTab.value) {
      emitChange(activeTab.value.id, text)
    }
  }
  reader.readAsText(file)
  input.value = ''
}

function exportTable() {
  const blob = new Blob([regexRows.value.map((row) => `${row.pattern}\t${row.replacement}`).join('\n')], {
    type: 'text/plain',
  })
  const url = URL.createObjectURL(blob)
  const a = document.createElement('a')
  a.href = url
  a.download = 'regex_table.tsv'
  document.body.appendChild(a)
  a.click()
  document.body.removeChild(a)
  URL.revokeObjectURL(url)
}
</script>

<template>
  <v-card class="editor-panel" elevation="2">
    <v-toolbar density="compact" class="tabs-toolbar" color="transparent">
      <v-tabs
        v-model="tabsModel"
        class="flex-1"
        height="38"
        slider-color="primary"
        grow
        show-arrows
      >
        <v-tab
          v-for="tab in tabs"
          :key="tab.id"
          :value="tab.id"
          class="tab-item"
        >
          <v-icon
            :color="tab.saved ? 'primary' : 'warning'"
            size="14"
            class="me-1"
          >
            {{ tab.saved ? 'mdi-circle-small' : 'mdi-circle-medium' }}
          </v-icon>
          <span class="tab-name">{{ tab.name }}</span>
          <v-btn
            icon="mdi-close"
            variant="text"
            size="x-small"
            @click="closeTab(tab.id, $event)"
          />
        </v-tab>
      </v-tabs>
      <v-spacer />
      <v-btn
        color="primary"
        size="small"
        prepend-icon="mdi-content-save"
        class="me-2"
        :disabled="!activeTab"
        @click="saveActive"
      >
        保存 (Ctrl+S)
      </v-btn>
      <v-btn
        color="secondary"
        size="small"
        prepend-icon="mdi-play"
        :loading="busy"
        :disabled="!activeTab"
        @click="runActive"
      >
        実行 (Ctrl+R)
      </v-btn>
    </v-toolbar>

    <div class="editor-toolbar">
      <div class="toolbar-group">
        <v-btn size="small" variant="text" @click="convertSelection((txt) => txt.toUpperCase())">
          大文字
        </v-btn>
        <v-btn size="small" variant="text" @click="convertSelection((txt) => txt.toLowerCase())">
          小文字
        </v-btn>
        <v-btn size="small" variant="text" @click="convertSelection((txt) => txt.trim())">
          Trim
        </v-btn>
      </div>
      <div class="toolbar-group">
        <v-btn size="small" variant="text" @click="wrapBold">
          **強調**
        </v-btn>
        <v-btn size="small" variant="text" @click="wrapInlineCode">
          `コード`
        </v-btn>
        <v-btn size="small" variant="text" @click="wrapWithTag">
          &lt;タグ&gt;
        </v-btn>
      </div>
      <div class="toolbar-group">
        <v-btn size="small" variant="text" @click="applyList('-')">
          箇条書き
        </v-btn>
        <v-btn size="small" variant="text" @click="duplicateLine">
          行複製
        </v-btn>
        <v-btn size="small" variant="text" @click="toggleComment">
          コメント
        </v-btn>
        <v-btn size="small" variant="text" @click="insertTimestamp">
          タイムスタンプ
        </v-btn>
        <v-btn
          size="small"
          variant="text"
          :color="tableMode ? 'primary' : undefined"
          @click="tableMode = !tableMode"
        >
          {{ tableMode ? 'テーブル編集中' : 'テーブルモード' }}
        </v-btn>
        <v-btn
          size="small"
          variant="text"
          v-if="tableMode"
          @click="addRow"
        >
          行追加
        </v-btn>
        <v-btn
          size="small"
          variant="text"
          v-if="tableMode"
          @click="exportTable"
        >
          TSV書き出し
        </v-btn>
        <v-btn
          size="small"
          variant="text"
          v-if="tableMode"
          @click="fileInputRef?.click()"
        >
          CSV/TSV読込
        </v-btn>
        <input
          ref="fileInputRef"
          type="file"
          accept=".csv,.tsv,.txt"
          class="d-none"
          @change="handleFileImport"
        />
      </div>
    </div>

    <div v-if="!tabs.length" class="empty-state">
      ファイルを開くとエディタが表示されます
    </div>
    <div v-else class="editor-body">
      <div v-if="tableMode" class="table-editor">
        <div class="table-header">
          <div>検索 (正規表現)</div>
          <div>置換後</div>
          <div></div>
        </div>
        <div class="table-rows" ref="tableRowsRef">
          <div
            v-for="(row, index) in regexRows"
            :key="index"
            class="table-row"
          >
            <textarea
              class="table-cell"
              :value="row.pattern"
              placeholder="pattern"
              spellcheck="false"
              data-field="pattern"
              @input="(e) => updateRow(index, 'pattern', (e.target as HTMLTextAreaElement).value)"
              @keydown="handleTableKeydown($event, index, 'pattern')"
            ></textarea>
            <textarea
              class="table-cell"
              :value="row.replacement"
              placeholder="replacement"
              spellcheck="false"
              data-field="replacement"
              @input="(e) =>
                updateRow(index, 'replacement', (e.target as HTMLTextAreaElement).value)"
              @keydown="handleTableKeydown($event, index, 'replacement')"
            ></textarea>
            <v-btn
              icon="mdi-delete"
              variant="text"
              color="error"
              size="small"
              @click="removeRow(index)"
            />
          </div>
        </div>
      </div>
      <textarea
        v-else
        ref="textareaRef"
        class="text-editor"
        :value="localContent"
        spellcheck="false"
        @input="handleInput"
        @keydown="handleKeydown"
      ></textarea>
    </div>
  </v-card>
</template>

<style scoped>
.editor-panel {
  height: 100%;
  display: flex;
  flex-direction: column;
}

.tabs-toolbar {
  min-height: 48px;
}

.tab-item {
  text-transform: none;
  justify-content: flex-start;
  gap: 4px;
}

.tab-name {
  max-width: 180px;
  overflow: hidden;
  text-overflow: ellipsis;
}

.editor-toolbar {
  display: flex;
  flex-wrap: wrap;
  gap: 12px;
  padding: 8px 12px;
  border-bottom: 1px solid rgba(255, 255, 255, 0.1);
}

.toolbar-group {
  display: flex;
  gap: 4px;
}

.text-editor {
  flex: 1;
  border: none;
  outline: none;
  resize: none;
  padding: 16px;
  font-size: 15px;
  line-height: 1.6;
  font-family: 'JetBrains Mono', 'Fira Code', Consolas, monospace;
  background: rgba(0, 0, 0, 0.2);
  color: inherit;
}

.empty-state {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  color: rgba(255, 255, 255, 0.4);
  font-size: 0.95rem;
}

.editor-body {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
}

.table-editor {
  flex: 1;
  display: flex;
  flex-direction: column;
  background: rgba(0, 0, 0, 0.15);
  border-radius: 6px;
  overflow: hidden;
}

.table-header {
  display: grid;
  grid-template-columns: 1fr 1fr 60px;
  font-size: 0.85rem;
  padding: 8px 12px;
  background: rgba(255, 255, 255, 0.08);
  font-weight: 600;
}

.table-rows {
  flex: 1;
  overflow-y: auto;
}

.table-row {
  display: grid;
  grid-template-columns: 1fr 1fr 60px;
  gap: 8px;
  padding: 8px 12px;
}

.table-row:nth-child(even) {
  background: rgba(255, 255, 255, 0.03);
}

.table-cell {
  width: 100%;
  min-height: 64px;
  border: 1px solid rgba(255, 255, 255, 0.15);
  border-radius: 4px;
  background: rgba(0, 0, 0, 0.2);
  color: inherit;
  font-family: 'JetBrains Mono', 'Fira Code', monospace;
  padding: 6px;
  resize: vertical;
}
.table-cell:focus {
  outline: 2px solid rgba(33, 150, 243, 0.7);
}
</style>
