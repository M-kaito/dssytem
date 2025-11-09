<script setup lang="ts">
import { computed, onMounted, onBeforeUnmount, ref, watch } from 'vue'
import { storeToRefs } from 'pinia'
import { dirname, join } from '@tauri-apps/api/path'
import { invoke } from '@tauri-apps/api/core'
import { open, save } from '@tauri-apps/plugin-dialog'
import { diff_match_patch, DIFF_DELETE, DIFF_INSERT } from 'diff-match-patch'
import { useAppStore } from '@/stores/app'
import { useFileStore } from '@/composables/useFileStore'
import { useFileSystem } from '@/composables/useFileSystem'
import { useProjectStore } from '@/stores/useProjectStore'
import { useSettingsStore } from '@/stores/useSettingsStore'
import { useMonacoPipelineBridge } from '@/composables/useMonacoPipelineBridge'
import { useRunnerBridge } from '@/composables/useRunnerBridge'
import { useRecorderBridge } from '@/composables/useRecorderBridge'
import { FileAPI } from '@/api/file'
import FileTreePanel from '@/components/file-tree/FileTreePanel.vue'
import TextEditorPanel from '@/components/editor/TextEditorPanel.vue'
import PipelinePanel from '@/components/pipeline/PipelinePanel.vue'
import RegexReplaceMenu from '@/components/pipeline/RegexReplaceMenu.vue'
import RegexTableEditorDialog from '@/components/pipeline/RegexTableEditorDialog.vue'
import PipelineStepLibrary from '@/components/pipeline/PipelineStepLibrary.vue'
import PipelineHistoryPanel from '@/components/pipeline/PipelineHistoryPanel.vue'
import StatusBar from '@/components/workspace/StatusBar.vue'
import { PIPELINE_STEP_TEMPLATES } from '@/constants/pipelineStepTemplates'
import type {
  PipelineResult,
  PipelineStep,
  PipelineArtifact,
  PipelineInputMode,
  RecordedStepPayload,
  PipelineHistoryEntry,
  PipelineHistoryFile,
} from '@/types/pipeline'
import type { FileNode } from '@/types/file'
import type { RegexTableRow } from '@/utils/regexTable'
import { parseRegexTableText } from '@/utils/regexTable'

const appStore = useAppStore()
const fileStore = useFileStore()
const fileSystem = useFileSystem()
const projectStore = useProjectStore()
const settingsStore = useSettingsStore()
const FILE_EXTENSION_CHOICES = ['txt', 'csv', 'tsv', 'md', 'yaml', 'yml']
const DEFAULT_FILE_EXTENSION = 'txt'

type RegexMenuSource = 'quick-step' | 'manual-input' | 'external'
type RegexMenuAction = 'table-import' | 'table-manual'

interface RegexMenuContext {
  source: RegexMenuSource
  template: Omit<PipelineStep, 'id'>
}

interface RegexTableSubmitPayload {
  rows: RegexTableRow[]
  options: {
    caseInsensitive: boolean
    multiline: boolean
  }
}

type ProjectEntryOption = {
  path: string
  relativePath: string
  label: string
  kind: 'file' | 'dir'
}

const pipelineSteps = ref<PipelineStep[]>([])
const pipelineResult = ref<PipelineResult | null>(null)
const selectedPipelineStepId = ref<string | null>(null)
const pipelineHistory = ref<PipelineHistoryEntry[]>([])
const historyLoading = ref(false)
const historyError = ref<string | null>(null)
const rightPaneTab = ref<'steps' | 'history'>('steps')
const editorPaneTab = ref<'editor' | 'preview'>('editor')
const previewMode = ref<'before' | 'diff' | 'after'>('after')
const previewLoading = ref(false)
const previewError = ref<string | null>(null)
const previewOutputCache = ref<Record<number, string>>({})
const previewRequestId = ref(0)
const previewStepBefore = ref('')
const previewStepAfter = ref('')
const dmp = new diff_match_patch()
const previewQuickSteps: Array<{
  label: string
  description: string
  step: Omit<PipelineStep, 'id'>
}> = [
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
const showRegexMenu = ref(false)
const showStepLibrary = ref(false)
const regexMenuContext = ref<RegexMenuContext | null>(null)
const regexWorkflowContext = ref<RegexMenuContext | null>(null)
const regexTableDialogOpen = ref(false)
const regexTableInitialRows = ref<RegexTableRow[]>([])
const regexTableMode = ref<'manual' | 'csv'>('manual')
const csvFileInputRef = ref<HTMLInputElement | null>(null)
const stepTemplates = PIPELINE_STEP_TEMPLATES
const NON_EXECUTABLE_STEP_TYPES = new Set(['export_file', 'input_collect'])
const PIPELINE_INPUT_MODE_ITEMS = [
  { value: 'artifact', title: 'アーティファクト' },
  { value: 'project', title: 'プロジェクト内ファイル' },
  { value: 'external', title: '外部ファイル' },
]

const { running, lastResult, lastError, execute, preview, previewSubset, reset } =
  useMonacoPipelineBridge()
const { running: runnerRunning, lastReport, lastError: runnerError, runPipeline } =
  useRunnerBridge()
const recorder = useRecorderBridge(() => projectStore.projectRoot)

const {
  projectRoot,
  lastGeneratedYaml,
} = storeToRefs(projectStore)

const { fontSizePx } = storeToRefs(settingsStore)

const {
  rootPath,
  treeChildren,
  treeMeta,
  selectedNodeId,
  expandedNodeIds,
  loadingTree,
  searchTerm,
  openedTabs,
  activeTabId,
  activeTab,
  nodeIndex,
} = storeToRefs(fileStore)

const expandedList = computed(() => Array.from(expandedNodeIds.value))
const runnerReport = computed(() => lastReport.value)
const deleteDialogOpen = ref(false)
const deleteTarget = ref<FileNode | null>(null)
const closeTabDialogOpen = ref(false)
const pendingCloseTabId = ref<string | null>(null)
const pendingCloseTab = computed(
  () => openedTabs.value.find((tab) => tab.id === pendingCloseTabId.value) ?? null
)

const workspaceFontStyle = computed(() => ({
  fontSize: fontSizePx.value,
}))

const availableArtifacts = computed(() =>
  pipelineSteps.value.flatMap((step) =>
    (step.outputs ?? []).map((artifact) => ({
      id: artifact.id,
      label: artifact.label ?? artifact.id,
      originStepId: step.id,
    }))
  )
)

const selectedPipelineStep = computed(() =>
  pipelineSteps.value.find((step) => step.id === selectedPipelineStepId.value) ?? null
)

const formattedSelectedStepParams = computed(() => {
  if (!selectedPipelineStep.value) return ''
  try {
    return JSON.stringify(selectedPipelineStep.value.params ?? {}, null, 2)
  } catch (error) {
    console.error('Failed to stringify pipeline params', error)
    return String(selectedPipelineStep.value.params ?? '')
  }
})

const projectEntries = computed<ProjectEntryOption[]>(() => {
  const root = projectRoot.value
  if (!root) return []
  const nodes = nodeIndex.value
  return Object.values(nodes).map((node) => {
    const relativePath = toProjectRelativePath(node.path, root)
    const labelPrefix = node.kind === 'dir' ? '📁 ' : ''
    return {
      path: node.path,
      relativePath,
      label: `${labelPrefix}${relativePath}`,
      kind: node.kind,
    }
  })
})

const stepSelectItems = computed(() =>
  pipelineSteps.value.map((step, index) => ({
    value: step.id,
    title: `Step ${index + 1}: ${step.name || step.type}`,
  }))
)

const stepNavigationItems = computed(() =>
  pipelineSteps.value.map((step, index) => ({
    id: step.id,
    label: step.name || step.type,
    index: index + 1,
    executable: step.enabled !== false && !NON_EXECUTABLE_STEP_TYPES.has(step.type),
    enabled: step.enabled !== false,
  }))
)

const projectEntrySelectItems = computed(() =>
  projectEntries.value.map((entry) => ({
    value: entry.relativePath || '.',
    title: entry.label,
  }))
)

const inputSuggestionItems = computed(() => {
  const artifactItems = availableArtifacts.value.map((artifact) => ({
    value: artifact.id,
    title: `${artifact.label} (artifact)`,
  }))
  const projectItems = projectEntries.value.map((entry) => ({
    value: entry.relativePath || '.',
    title: `${entry.label} (project)`,
  }))
  return [...artifactItems, ...projectItems]
})

const artifactSelectItems = computed(() =>
  availableArtifacts.value.map((artifact) => ({
    value: artifact.id,
    title: artifact.label,
  }))
)

const executableStepList = computed(() => pipelineSteps.value.filter(isExecutableStep))

const previewStepLabels = computed(() => {
  if (!selectedPipelineStepId.value) {
    return {
      beforeLabel: '入力テキスト',
      afterLabel: '入力テキスト',
    }
  }
  const { beforeCount, afterCount } = computeStepPreviewCounts(selectedPipelineStepId.value)
  const execList = executableStepList.value
  const describe = (step: PipelineStep | null) => {
    if (!step) return '入力テキスト'
    const orderIndex = pipelineSteps.value.findIndex((candidate) => candidate.id === step.id)
    const title = step.name || step.type
    return `Step ${orderIndex + 1}: ${title}`
  }
  const beforeStep = beforeCount === 0 ? null : execList[beforeCount - 1]
  const afterStep = afterCount === 0 ? null : execList[afterCount - 1]
  return {
    beforeLabel: describe(beforeStep),
    afterLabel: describe(afterStep),
  }
})

const previewDiffHtml = computed(() => {
  if (previewMode.value !== 'diff') return ''
  const before = previewStepBefore.value ?? ''
  const after = previewStepAfter.value ?? ''
  const diffs = dmp.diff_main(before, after)
  dmp.diff_cleanupSemantic(diffs)

  const escapeHtml = (value: string) =>
    value
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;')
      .replace(/'/g, '&#39;')

  const chunkToHtml = (text: string, kind: 'add' | 'remove' | 'equal') => {
    if (!text.length) {
      return `<div class="diff-line diff-${kind}">&nbsp;</div>`
    }
    return text
      .split('\n')
      .map((line) => `<div class="diff-line diff-${kind}">${escapeHtml(line || ' ')}</div>`)
      .join('')
  }

  return diffs
    .map(([op, text]) => {
      if (op === DIFF_INSERT) return chunkToHtml(text, 'add')
      if (op === DIFF_DELETE) return chunkToHtml(text, 'remove')
      return chunkToHtml(text, 'equal')
    })
    .join('')
})

const selectedStepName = computed({
  get: () => selectedPipelineStep.value?.name ?? '',
  set: (value: string) => {
    const step = selectedPipelineStep.value
    if (!step) return
    ensureStepStructure(step)
    step.name = value
  },
})

const selectedStepTags = computed<string[]>({
  get: () => selectedPipelineStep.value?.tags ?? [],
  set: (value: string[]) => {
    const step = selectedPipelineStep.value
    if (!step) return
    ensureStepStructure(step)
    step.tags = value
  },
})

const selectedStepNotes = computed({
  get: () => selectedPipelineStep.value?.meta?.notes ?? '',
  set: (value: string) => {
    const step = selectedPipelineStep.value
    if (!step) return
    ensureStepStructure(step)
    if (!step.meta) {
      step.meta = {}
    }
    step.meta.notes = value || undefined
  },
})

const selectedStepInputsProxy = computed({
  get: () => {
    const step = selectedPipelineStep.value
    if (!step) return []
    ensureStepStructure(step)
    return step.inputs ?? ['']
  },
  set: (value: Array<string | { value?: string }> | null) => {
    const step = selectedPipelineStep.value
    if (!step) return
    ensureStepStructure(step)
    const entries = Array.isArray(value) ? value : []
    const normalized = entries
      .map((entry) => (typeof entry === 'string' ? entry : entry?.value ?? ''))
      .filter((entry) => entry.length > 0)
    step.inputs = normalized.length ? normalized : ['']
  },
})

const selectedInputMode = computed<PipelineInputMode>({
  get: () => {
    const step = selectedPipelineStep.value
    if (!step) return 'project'
    ensureStepStructure(step)
    return step.meta?.input?.mode ?? 'project'
  },
  set: (mode: PipelineInputMode) => {
    if (!selectedPipelineStep.value) return
    if (!selectedPipelineStep.value.meta) {
      selectedPipelineStep.value.meta = {}
    }
    if (!selectedPipelineStep.value.meta.input) {
      selectedPipelineStep.value.meta.input = { mode }
    }
    selectedPipelineStep.value.meta.input.mode = mode
    if (mode === 'artifact') {
      selectedPipelineStep.value.meta.input.path = undefined
    } else {
      selectedPipelineStep.value.meta.input.sourceId = undefined
    }
  },
})

const selectedInputSource = computed({
  get: () => {
    const step = selectedPipelineStep.value
    if (!step) return ''
    ensureStepStructure(step)
    const inputMeta = step.meta?.input
    if (!inputMeta) return ''
    if (selectedInputMode.value === 'artifact') {
      return inputMeta.sourceId ?? ''
    }
    return inputMeta.path ?? ''
  },
  set: (value: string) => {
    const step = selectedPipelineStep.value
    if (!step) return
    ensureStepStructure(step)
    if (!step.meta) {
      step.meta = {}
    }
    if (!step.meta.input) {
      step.meta.input = { mode: selectedInputMode.value }
    }
    if (selectedInputMode.value === 'artifact') {
      step.meta.input.sourceId = value || undefined
      step.meta.input.path = undefined
    } else {
      step.meta.input.path = value || undefined
      step.meta.input.sourceId = undefined
    }
  },
})

const selectedExportPath = computed(() => {
  const step = selectedPipelineStep.value
  if (!step || step.type !== 'export_file') return ''
  ensureStepStructure(step)
  const params = normalizeStepParams(step.params)
  return typeof params.path === 'string' ? params.path : ''
})

const selectedExportAskPath = computed(() => {
  const step = selectedPipelineStep.value
  if (!step || step.type !== 'export_file') return true
  ensureStepStructure(step)
  const params = normalizeStepParams(step.params)
  return params.ask_path !== false
})

const selectedExportBackup = computed(() => {
  const step = selectedPipelineStep.value
  if (!step || step.type !== 'export_file') return true
  ensureStepStructure(step)
  const params = normalizeStepParams(step.params)
  return params.create_backup !== false
})

const isExportStep = computed(() => selectedPipelineStep.value?.type === 'export_file')
const isInputOnlyStep = computed(() => selectedPipelineStep.value?.type === 'input_collect')

function formatHistoryTimestamp(ts: number) {
  const date = new Date(ts)
  if (Number.isNaN(date.getTime())) {
    return '-'
  }
  return new Intl.DateTimeFormat('ja-JP', {
    year: 'numeric',
    month: '2-digit',
    day: '2-digit',
    hour: '2-digit',
    minute: '2-digit',
    second: '2-digit',
  }).format(date)
}

function createHistoryEntry(filePath: string, payload: PipelineHistoryFile): PipelineHistoryEntry {
  const fileName = filePath.split(/[/\\]/).pop() ?? 'history.json'
  const steps = Array.isArray(payload.steps) ? payload.steps : []
  const timestamps = steps
    .map((step) => (typeof step.ts === 'number' ? step.ts : 0))
    .filter((value) => value > 0)
  const updatedAt = timestamps.length ? Math.max(...timestamps) : Date.now()
  const createdAt = timestamps.length ? Math.min(...timestamps) : updatedAt
  return {
    sessionId: payload.session_id || fileName.replace('manual_steps_', '').replace('.json', ''),
    editorFile: payload.editor_file || '-',
    filePath,
    fileName,
    steps,
    stepCount: steps.length,
    updatedAtLabel: formatHistoryTimestamp(updatedAt),
    updatedAtTs: updatedAt,
    createdAtLabel: formatHistoryTimestamp(createdAt),
    createdAtTs: createdAt,
  }
}

async function refreshPipelineHistory(options: { silent?: boolean } = {}) {
  if (!projectRoot.value) {
    pipelineHistory.value = []
    historyError.value = null
    return
  }
  historyLoading.value = true
  historyError.value = null
  const silent = options.silent ?? false
  try {
    const historyPath = await join(projectRoot.value, 'history')
    const result = await fileSystem.readDirectoryChildren(historyPath)
    if (!result.success) {
      const missing =
        result.error?.includes('存在') ||
        result.error?.includes('No such file') ||
        result.error?.includes('not found')
      if (missing) {
        pipelineHistory.value = []
        historyError.value = null
        return
      }
      throw new Error(result.error)
    }
    const files = (result.data ?? []).filter(
      (node) =>
        node.kind === 'file' &&
        node.name.startsWith('manual_steps_') &&
        node.name.endsWith('.json')
    )
    if (!files.length) {
      pipelineHistory.value = []
      historyError.value = null
      return
    }
    const entries: PipelineHistoryEntry[] = []
    for (const node of files) {
      const content = await FileAPI.readFile(node.path)
      if (!content.success) {
        console.error('history read failed', node.path, content.error)
        if (!silent) {
          appStore.addNotification({
            type: 'error',
            message: `履歴ファイルの読み込みに失敗しました: ${node.name}`,
            duration: 4000,
          })
        }
        continue
      }
      try {
        const parsed = JSON.parse(content.data.content) as PipelineHistoryFile
        entries.push(createHistoryEntry(node.path, parsed))
      } catch (error) {
        console.error('history parse failed', error)
        if (!silent) {
          appStore.addNotification({
            type: 'error',
            message: `履歴JSONの解析に失敗しました: ${node.name}`,
            duration: 4000,
          })
        }
      }
    }
    entries.sort((a, b) => b.updatedAtTs - a.updatedAtTs)
    pipelineHistory.value = entries
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error)
    historyError.value = message
    if (!silent) {
      appStore.addNotification({
        type: 'error',
        message: `履歴の読み込みに失敗しました: ${message}`,
        duration: 4000,
      })
    }
  } finally {
    historyLoading.value = false
  }
}

function resolveRegexSourceLabel(source?: RegexMenuSource | null) {
  switch (source) {
    case 'quick-step':
      return 'クイックステップ'
    case 'manual-input':
      return 'ステップ追加'
    case 'external':
      return '外部操作'
    default:
      return undefined
  }
}

const regexMenuSourceLabel = computed(() => resolveRegexSourceLabel(regexMenuContext.value?.source))
const regexWorkflowSourceLabel = computed(() =>
  resolveRegexSourceLabel(regexWorkflowContext.value?.source)
)

function openStepLibrary() {
  showStepLibrary.value = true
}

function closeStepLibrary() {
  showStepLibrary.value = false
}
type TauriWindow = Window & {
  __TAURI__?: unknown
  __TAURI_IPC__?: unknown
  __TAURI_INTERNALS__?: unknown
}

function isTauriRuntime(): boolean {
  if (typeof window === 'undefined') return false
  const userAgent = window.navigator?.userAgent?.toLowerCase() ?? ''
  if (userAgent.includes('tauri')) {
    return true
  }
  const candidate = window as TauriWindow
  return Boolean(candidate.__TAURI__ ?? candidate.__TAURI_IPC__ ?? candidate.__TAURI_INTERNALS__)
}

type MenuAction =
  | 'file:new'
  | 'file:save'
  | 'file:close'
  | 'project:new'
  | 'project:select'
  | 'project:generate'
  | 'pipeline:dry-run'
  | 'pipeline:apply'
  | 'pipeline:execute'
  | 'pipeline:reset'
  | 'tree:refresh'

type MenuItemEntry = {
  type?: 'item'
  label: string
  icon?: string
  action: MenuAction
  shortcut?: string
  requiresProject?: boolean
  requiresActiveTab?: boolean
}

type MenuDividerEntry = {
  type: 'divider'
  id: string
}

type MenuEntry = MenuItemEntry | MenuDividerEntry

type MenuGroup = {
  label: string
  entries: MenuEntry[]
}

const menuGroups: MenuGroup[] = [
  {
    label: 'ファイル',
    entries: [
      { label: '新規プロジェクト...', icon: 'mdi-folder-plus', action: 'project:new' },
      { label: 'プロジェクトを開く...', icon: 'mdi-folder-open', action: 'project:select' },
      { type: 'divider', id: 'file-divider-1' },
      {
        label: '新規ファイル...',
        icon: 'mdi-file-plus',
        action: 'file:new',
        shortcut: 'Ctrl+N',
      },
      {
        label: '保存',
        icon: 'mdi-content-save',
        action: 'file:save',
        shortcut: 'Ctrl+S',
        requiresActiveTab: true,
      },
      {
        label: 'タブを閉じる',
        icon: 'mdi-tab-remove',
        action: 'file:close',
        shortcut: 'Ctrl+W',
        requiresActiveTab: true,
      },
      { type: 'divider', id: 'file-divider-2' },
      {
        label: 'YAMLを生成',
        icon: 'mdi-file-tree',
        action: 'project:generate',
        requiresProject: true,
      },
    ],
  },
  {
    label: '実行',
    entries: [
      {
        label: 'パイプラインを実行',
        icon: 'mdi-play',
        action: 'pipeline:execute',
        requiresActiveTab: true,
      },
      {
        label: 'dry-run',
        icon: 'mdi-run-fast',
        action: 'pipeline:dry-run',
        requiresProject: true,
      },
      {
        label: 'Apply',
        icon: 'mdi-play-circle',
        action: 'pipeline:apply',
        requiresProject: true,
      },
      {
        label: '結果をリセット',
        icon: 'mdi-refresh',
        action: 'pipeline:reset',
      },
    ],
  },
  {
    label: '表示',
    entries: [
      {
        label: 'ファイルツリーを再読み込み',
        icon: 'mdi-folder-refresh',
        action: 'tree:refresh',
        requiresProject: true,
      },
    ],
  },
]

watch(lastResult, (result) => {
  if (result) {
    pipelineResult.value = result
  }
})

watch(runnerError, (error) => {
  if (error) {
    appStore.addNotification({
      type: 'error',
      message: `Pipeline Runner エラー: ${error}`,
      duration: 4000,
    })
  }
})

watch(lastError, (error) => {
  if (error) {
    appStore.addNotification({
      type: 'error',
      message: `パイプライン実行に失敗しました: ${error}`,
      duration: 4000,
    })
  }
})

function isMenuDivider(entry: MenuEntry): entry is MenuDividerEntry {
  return entry.type === 'divider'
}

function isMenuItem(entry: MenuEntry): entry is MenuItemEntry {
  return !isMenuDivider(entry)
}

function isMenuEntryDisabled(entry: MenuEntry) {
  if (!isMenuItem(entry)) {
    return true
  }
  if (entry.requiresProject && !projectRoot.value) {
    return true
  }
  if (entry.requiresActiveTab && !activeTab.value) {
    return true
  }
  return false
}

function sanitizeExtensionCandidate(candidate?: string | null) {
  if (!candidate) return ''
  return candidate.replace(/^\.+/, '').trim().toLowerCase()
}

function promptForExtensionChoice() {
  if (typeof window === 'undefined') {
    return DEFAULT_FILE_EXTENSION
  }
  const message = [
    'ファイル名に拡張子がありません。',
    `付与する拡張子を入力してください (例: ${FILE_EXTENSION_CHOICES.join(', ')})`,
  ].join('\n')
  const response = window.prompt(message, DEFAULT_FILE_EXTENSION)
  const sanitized = sanitizeExtensionCandidate(response)
  return sanitized || DEFAULT_FILE_EXTENSION
}

function hasExplicitExtension(filePath: string) {
  const trimmed = filePath.trim()
  if (!trimmed) return false
  const normalized = trimmed.replace(/\\/g, '/')
  const baseName = normalized.split('/').pop() ?? ''
  if (!baseName) return false
  if (baseName.startsWith('.')) {
    return baseName.length > 1 && !baseName.endsWith('.')
  }
  const dotIndex = baseName.lastIndexOf('.')
  return dotIndex > 0 && dotIndex < baseName.length - 1
}

function ensurePathHasExtension(
  path: string | null,
  options?: { allowChoice?: boolean }
) {
  if (!path) return null
  const trimmed = path.trim()
  if (!trimmed) return null
  if (hasExplicitExtension(trimmed)) {
    return trimmed
  }
  const allowChoice = options?.allowChoice !== false
  const extension = allowChoice ? promptForExtensionChoice() : DEFAULT_FILE_EXTENSION
  const sanitizedPath = trimmed.replace(/[.]+$/, '')
  return `${sanitizedPath}.${extension}`
}

function normalizeSlashes(value: string) {
  return value.replace(/\\/g, '/')
}

function toProjectRelativePath(path: string, root: string) {
  const normalizedPath = normalizeSlashes(path)
  const normalizedRoot = normalizeSlashes(root)
  if (normalizedPath === normalizedRoot) return '.'
  if (normalizedPath.startsWith(normalizedRoot)) {
    const sliced = normalizedPath.slice(normalizedRoot.length).replace(/^\/+/, '')
    return sliced || '.'
  }
  return normalizedPath
}

function normalizeDialogResult(value: unknown): string | null {
  if (!value) return null
  if (Array.isArray(value)) {
    return value[0] ?? null
  }
  return typeof value === 'string' ? value : null
}

function normalizeDialogList(value: unknown): string[] {
  if (!value) return []
  if (Array.isArray(value)) {
    return value.filter((entry): entry is string => typeof entry === 'string')
  }
  return typeof value === 'string' ? [value] : []
}

function promptForDirectoryPath(message: string, defaultPath?: string) {
  const input = window.prompt(message, defaultPath ?? '')
  if (!input) return null
  return input.trim() || null
}

function promptForSavePath(message: string, defaultPath?: string) {
  const input = window.prompt(message, defaultPath ?? '')
  if (!input) return null
  return input.trim() || null
}

async function selectDirectory(message: string, defaultPath?: string) {
  if (!isTauriRuntime()) {
    return promptForDirectoryPath(message, defaultPath)
  }

  try {
    const result = await open({
      directory: true,
      multiple: false,
      defaultPath,
      title: message,
    })
    return normalizeDialogResult(result)
  } catch (error) {
    appStore.addNotification({
      type: 'error',
      message: `フォルダ選択に失敗しました: ${error}`,
      duration: 4000,
    })
    return promptForDirectoryPath(message, defaultPath)
  }
}

async function selectSavePath(message: string, defaultPath?: string) {
  const ensureExtension = (value: string | null, allowChoice: boolean) =>
    ensurePathHasExtension(value, { allowChoice })
  const tauriRuntime = isTauriRuntime()
  if (!tauriRuntime) {
    return ensureExtension(promptForSavePath(message, defaultPath), true)
  }

  try {
    const result = await save({
      defaultPath,
      title: message,
      filters: [
        {
          name: 'テキスト',
          extensions: FILE_EXTENSION_CHOICES,
        },
      ],
    })
    return ensureExtension(normalizeDialogResult(result), false)
  } catch (error) {
    appStore.addNotification({
      type: 'error',
      message: `ファイル保存ダイアログに失敗しました: ${error}`,
      duration: 4000,
    })
    return ensureExtension(promptForSavePath(message, defaultPath), true)
  }
}

async function importExternalEntries(options: { kind: 'file' | 'dir'; destination?: string }) {
  if (!projectRoot.value) {
    appStore.addNotification({
      type: 'warning',
      message: 'プロジェクトを先に選択してください',
      duration: 3000,
    })
    return []
  }
  if (!isTauriRuntime()) {
    appStore.addNotification({
      type: 'error',
      message: '取り込みはデスクトップアプリでのみ利用できます',
      duration: 4000,
    })
    return []
  }

  const title =
    options.kind === 'dir' ? '取り込むフォルダを選択してください' : '取り込むファイルを選択してください'
  let selection: unknown
  try {
    selection = await open({
      directory: options.kind === 'dir',
      multiple: true,
      title,
    })
  } catch (error) {
    appStore.addNotification({
      type: 'error',
      message: `取り込み対象の選択に失敗しました: ${error}`,
      duration: 4000,
    })
    return []
  }

  const selected = normalizeDialogList(selection)
  if (!selected.length) {
    return []
  }

  const destination = options.destination?.trim().replace(/^\/+/, '') ?? ''

  try {
    const imported = await invoke<string[]>('import_entries', {
      sources: selected,
      projectRoot: projectRoot.value,
      targetDir: destination || null,
    })
    await fileStore.refreshTree()
    appStore.addNotification({
      type: 'success',
      message: `${imported.length}件の${options.kind === 'dir' ? 'フォルダ' : 'ファイル'}を取り込みました`,
      duration: 3000,
    })
    return imported
  } catch (error) {
    appStore.addNotification({
      type: 'error',
      message: `取り込みに失敗しました: ${error}`,
      duration: 4000,
    })
    return []
  }
}

function shouldIgnoreShortcut(event: KeyboardEvent) {
  const target = event.target as HTMLElement | null
  if (!target) return false
  const tagName = target.tagName
  if (['INPUT', 'TEXTAREA', 'SELECT'].includes(tagName)) {
    return true
  }
  if ((target as HTMLElement).isContentEditable) {
    return true
  }
  return false
}

async function handleWorkspaceKeydown(event: KeyboardEvent) {
  if (event.key !== 'Delete') return
  if (deleteDialogOpen.value) return
  if (shouldIgnoreShortcut(event)) return
  const nodeId = selectedNodeId.value
  if (!nodeId) return
  const node = nodeIndex.value[nodeId]
  if (!node) return
  event.preventDefault()
  await handleDelete(node)
}


async function applyWorkspaceRoot(path: string) {
  projectStore.setProjectRoot(path)
  fileStore.setRootPath(path)
  await fileStore.loadRoot(path)
  await projectStore.loadProjectYaml()
}

watch(
  projectRoot,
  async (path) => {
    if (path) {
      fileStore.setRootPath(path)
      await fileStore.loadRoot(path)
      await refreshPipelineHistory({ silent: true })
    } else {
      pipelineHistory.value = []
      historyError.value = null
    }
  },
  { immediate: true }
)

watch(
  pipelineSteps,
  (steps) => {
    steps.forEach((step) => ensureStepStructure(step))
    if (!steps.length) {
      selectedPipelineStepId.value = null
      return
    }
    const exists = steps.some((step) => step.id === selectedPipelineStepId.value)
    if (!exists) {
      selectedPipelineStepId.value = steps[0].id
    }
  },
  { deep: true, immediate: true }
)

watch(
  selectedPipelineStep,
  (step) => {
    if (step) {
      ensureStepStructure(step)
    }
  },
  { immediate: true }
)

function isExecutableStep(step: PipelineStep) {
  return step.enabled !== false && !NON_EXECUTABLE_STEP_TYPES.has(step.type)
}

function resetPreviewCache(initialContent?: string) {
  previewOutputCache.value = {}
  const base = initialContent ?? activeTab.value?.content ?? ''
  if (base) {
    previewOutputCache.value[0] = base
  }
}

function getExecutableSteps() {
  return pipelineSteps.value.filter(isExecutableStep)
}

function computeStepPreviewCounts(stepId: string | null) {
  const steps = pipelineSteps.value
  let executed = 0
  let beforeCount = 0
  let afterCount = 0
  let found = false
  for (const step of steps) {
    const executable = isExecutableStep(step)
    if (step.id === stepId) {
      beforeCount = executed
      afterCount = executable ? executed + 1 : executed
      found = true
      break
    }
    if (executable) {
      executed += 1
    }
  }
  if (!found) {
    beforeCount = executed
    afterCount = executed
  }
  const totalExecutable = getExecutableSteps().length
  beforeCount = Math.min(beforeCount, totalExecutable)
  afterCount = Math.min(afterCount, totalExecutable)
  return { beforeCount, afterCount }
}

async function getOutputAfter(count: number) {
  if (!activeTab.value) return ''
  if (count <= 0) {
    const base = activeTab.value.content
    previewOutputCache.value[0] = base
    return base
  }
  if (previewOutputCache.value[count] !== undefined) {
    return previewOutputCache.value[count]
  }
  const execSteps = getExecutableSteps()
  const slice = execSteps.slice(0, count)
  if (!slice.length) {
    const base = activeTab.value.content
    previewOutputCache.value[0] = base
    return base
  }
  const result = await previewSubset(activeTab.value.content, slice, {
    projectRoot: projectRoot.value,
  })
  if (!result) {
    return activeTab.value.content
  }
  previewOutputCache.value[count] = result.output
  return result.output
}

async function refreshPreviewForSelectedStep(stepId?: string | null) {
  const targetId = stepId ?? selectedPipelineStepId.value
  if (!targetId || !activeTab.value) {
    previewStepBefore.value = ''
    previewStepAfter.value = ''
    return
  }
  const { beforeCount, afterCount } = computeStepPreviewCounts(targetId)
  previewLoading.value = true
  previewError.value = null
  const requestId = ++previewRequestId.value
  try {
    const before = await getOutputAfter(beforeCount)
    const after =
      afterCount === beforeCount ? before : await getOutputAfter(afterCount)
    if (previewRequestId.value !== requestId) return
    previewStepBefore.value = before
    previewStepAfter.value = after
  } catch (error) {
    if (previewRequestId.value !== requestId) return
    previewError.value = error instanceof Error ? error.message : String(error)
    previewStepBefore.value = ''
    previewStepAfter.value = ''
  } finally {
    if (previewRequestId.value === requestId) {
      previewLoading.value = false
    }
  }
}

watch(
  () => activeTab.value?.content,
  (content) => {
    resetPreviewCache(content ?? '')
    refreshPreviewForSelectedStep()
  }
)

watch(
  pipelineSteps,
  () => {
    resetPreviewCache(activeTab.value?.content ?? '')
    refreshPreviewForSelectedStep()
  },
  { deep: true, immediate: true }
)

watch(
  selectedPipelineStepId,
  (id) => {
    if (id) {
      refreshPreviewForSelectedStep(id)
    }
  },
  { immediate: true }
)

onMounted(() => {
  if (rootPath.value) {
    fileStore.loadRoot(rootPath.value)
  } else if (projectRoot.value) {
    fileStore.loadRoot(projectRoot.value)
  }
  window.addEventListener('keydown', handleWorkspaceKeydown)
})

onBeforeUnmount(() => {
  window.removeEventListener('keydown', handleWorkspaceKeydown)
})

function createStep(step: Omit<PipelineStep, 'id'>): PipelineStep {
  return {
    ...step,
    id: `step_${Date.now()}_${Math.random().toString(36).slice(2)}`,
  }
}

function createDefaultOutput(step: PipelineStep, index = 0): PipelineArtifact {
  const base = step.name || step.type || 'output'
  return {
    id: `${base}_${index + 1}`,
    slot: `slot_${index + 1}`,
    label: `${base} 出力 #${index + 1}`,
    pattern: '',
    description: '',
  }
}

function ensureStepStructure(step: PipelineStep) {
  if (!step.params || typeof step.params !== 'object') {
    step.params = {}
  }
  if (!Array.isArray(step.inputs) || !step.inputs.length) {
    step.inputs = ['']
  }
  if (!Array.isArray(step.outputs) || !step.outputs.length) {
    step.outputs = [createDefaultOutput(step)]
  }
  if (!step.meta) {
    step.meta = {}
  }
  if (!step.meta.input) {
    step.meta.input = {
      mode: 'project',
      path: '',
    }
  } else {
    step.meta.input.mode = step.meta.input.mode ?? 'project'
  }
}

function addPipelineStep(step: Omit<PipelineStep, 'id'>) {
  const created = createStep(step)
  ensureStepStructure(created)
  pipelineSteps.value.push(created)
  return created
}

function findPipelineStep(stepId: string) {
  return pipelineSteps.value.find((step) => step.id === stepId) ?? null
}

function updateStepParams(stepId: string, updates: Record<string, unknown>) {
  const target = findPipelineStep(stepId)
  if (!target) return
  const params = normalizeStepParams(target.params)
  Object.assign(params, updates)
}

function normalizeStepParams(params: unknown): Record<string, unknown> {
  if (params && typeof params === 'object' && !Array.isArray(params)) {
    return params as Record<string, unknown>
  }
  return {}
}

function splitPipelineSteps(steps: PipelineStep[]) {
  const transformSteps: PipelineStep[] = []
  const exportSteps: PipelineStep[] = []
  steps.forEach((step) => {
    if (step.type === 'export_file') {
      exportSteps.push(step)
      return
    }
    if (NON_EXECUTABLE_STEP_TYPES.has(step.type)) {
      return
    }
    transformSteps.push(step)
  })
  return { transformSteps, exportSteps }
}

function buildDefaultExportPath(step: PipelineStep) {
  const root = projectRoot.value || rootPath.value || ''
  if (!root) return undefined
  const stamp = new Date().toISOString().replace(/[-:T]/g, '').replace(/\..+/, '')
  const baseName = (step.name || step.type).replace(/\s+/g, '_')
  return `${root}/output/${baseName}_${stamp}.txt`
}

async function runExportSteps(exportSteps: PipelineStep[], content: string | null) {
  if (!exportSteps.length) return
  const source = content ?? ''
  for (const step of exportSteps) {
    const params = normalizeStepParams(step.params)
    let destination = typeof params.path === 'string' ? params.path.trim() : ''
    const askPath = params.ask_path !== false || !destination
    if (askPath) {
      const defaultPath = destination || buildDefaultExportPath(step)
      destination =
        (await selectSavePath('書き出し先のファイルを選択してください', defaultPath)) ?? ''
    }
    if (!destination) {
      appStore.addNotification({
        type: 'info',
        message: 'エクスポートをキャンセルしました',
        duration: 2500,
      })
      continue
    }
    const writeResult = await FileAPI.writeFile(destination, source, {
      createBackup: params.create_backup !== false,
      encoding: typeof params.encoding === 'string' ? params.encoding : undefined,
    })
    if (!writeResult.success) {
      appStore.addNotification({
        type: 'error',
        message: `エクスポートに失敗しました: ${writeResult.error}`,
        duration: 4000,
      })
      continue
    }
    appStore.addNotification({
      type: 'success',
      message: `書き出しました: ${destination}`,
      duration: 3000,
    })
  }
}

function openRegexMenu(template: Omit<PipelineStep, 'id'>, source: RegexMenuSource) {
  regexMenuContext.value = { template, source }
  showRegexMenu.value = true
}

function closeRegexMenu() {
  showRegexMenu.value = false
  regexMenuContext.value = null
}

function createRegexRow(initial?: Partial<RegexTableRow>): RegexTableRow {
  return {
    pattern: initial?.pattern ?? '',
    replacement: initial?.replacement ?? '',
  }
}

function setRegexWorkflowContext(context: RegexMenuContext) {
  regexWorkflowContext.value = context
}

function openRegexTableDialog(options: {
  context: RegexMenuContext
  mode: 'manual' | 'csv'
  rows?: RegexTableRow[]
}) {
  setRegexWorkflowContext(options.context)
  regexTableMode.value = options.mode
  const baseRows = (options.rows?.length ? options.rows : [createRegexRow()]).map((row) => ({
    pattern: row.pattern,
    replacement: row.replacement,
  }))
  regexTableInitialRows.value = baseRows
  regexTableDialogOpen.value = true
}

function resetRegexTableDialog() {
  regexTableDialogOpen.value = false
  regexTableInitialRows.value = []
  regexWorkflowContext.value = null
  regexTableMode.value = 'manual'
}

function startManualRegexWorkflow(context: RegexMenuContext) {
  openRegexTableDialog({
    context,
    mode: 'manual',
    rows: [createRegexRow()],
  })
}

function startCsvRegexWorkflow(context: RegexMenuContext) {
  setRegexWorkflowContext(context)
  regexTableMode.value = 'csv'
  const input = csvFileInputRef.value
  if (!input) {
    appStore.addNotification({
      type: 'error',
      message: 'CSV/TSV の読み込みに必要な入力フィールドを初期化できませんでした',
      duration: 4000,
    })
    return
  }
  input.value = ''
  input.click()
}

async function handleCsvFileSelection(event: Event) {
  const input = event.target as HTMLInputElement
  const file = input.files?.[0]
  input.value = ''
  if (!file) {
    return
  }
  try {
    const text = await file.text()
    const rows = parseRegexTableText(text)
    if (!rows.length) {
      appStore.addNotification({
        type: 'warning',
        message: 'CSV/TSV から有効なパターンが見つかりませんでした',
        duration: 3000,
      })
      return
    }
    const context = regexWorkflowContext.value
    if (!context) {
      appStore.addNotification({
        type: 'error',
        message: '正規表現ステップのコンテキストが見つかりませんでした',
        duration: 4000,
      })
      return
    }
    openRegexTableDialog({
      context,
      mode: 'csv',
      rows,
    })
  } catch (error) {
    appStore.addNotification({
      type: 'error',
      message: `CSV/TSV の読み込みに失敗しました: ${error}`,
      duration: 4000,
    })
  }
}

async function finalizeStepInsertion(step: Omit<PipelineStep, 'id'>, options?: { notify?: boolean }) {
  const created = addPipelineStep(step)
  selectedPipelineStepId.value = created.id
  if (activeTab.value && step.params) {
    const payload: RecordedStepPayload = {
      ts: Date.now(),
      type: step.type,
      params: step.params as Record<string, unknown>,
      name: step.name,
      tags: step.tags,
      inputs: step.inputs,
      outputs: step.outputs,
      meta: step.meta,
    }
    let recorded = false
    try {
      await recorder.recordStep(activeTab.value.path, payload)
      recorded = true
    } catch (error) {
      console.error('recordStep failed', error)
    } finally {
      if (recorded) {
        await refreshPipelineHistory({ silent: true })
      }
    }
  }
  if (options?.notify !== false) {
    appStore.addNotification({
      type: 'success',
      message: 'ステップを追加しました',
      duration: 2000,
    })
  }
}

async function handleInsertStep(step: Omit<PipelineStep, 'id'>, options?: { source?: RegexMenuSource }) {
  if (step.type === 'regex_replace') {
    openRegexMenu(step, options?.source ?? 'quick-step')
    return
  }
  await finalizeStepInsertion(step)
}

async function handleCreateStep(step: Omit<PipelineStep, 'id'>) {
  closeStepLibrary()
  await handleInsertStep(step, { source: 'manual-input' })
}

function handleQuickStepInsert(step: Omit<PipelineStep, 'id'>) {
  handleInsertStep(step, { source: 'quick-step' })
}

async function handleInsertHistoryStep(step: RecordedStepPayload) {
  await finalizeStepInsertion({
    type: step.type,
    enabled: true,
    name: step.name,
    params: normalizeStepParams(step.params),
    tags: step.tags ?? undefined,
    inputs: step.inputs ?? undefined,
    outputs: step.outputs ?? undefined,
    meta: step.meta ?? undefined,
  })
}

function handleInspectStep(stepId: string) {
  selectedPipelineStepId.value = stepId
}

function handleAddStep() {
  openStepLibrary()
}

async function handleCustomStepRequest() {
  closeStepLibrary()
  const type = window.prompt('追加するステップタイプを入力してください (例: trim)')
  if (!type) return
  const normalized = type.trim()
  if (!normalized) return
  await handleInsertStep(
    {
      type: normalized,
      enabled: true,
      params: {},
    },
    { source: 'manual-input' }
  )
}

function handleRegexMenuSelect(action: RegexMenuAction) {
  const context = regexMenuContext.value
  if (!context) {
    closeRegexMenu()
    return
  }

  if (action === 'table-manual') {
    startManualRegexWorkflow(context)
  } else {
    startCsvRegexWorkflow(context)
  }
  closeRegexMenu()
}

function handleRegexTableClose() {
  resetRegexTableDialog()
}

async function handleRegexTableSubmit(payload: RegexTableSubmitPayload) {
  const context = regexWorkflowContext.value
  if (!context) {
    appStore.addNotification({
      type: 'error',
      message: '正規表現ステップのコンテキストを取得できませんでした',
      duration: 4000,
    })
    return
  }

  const normalizedRows = (payload.rows ?? [])
    .map((row) => ({
      pattern: typeof row.pattern === 'string' ? row.pattern : '',
      replacement: typeof row.replacement === 'string' ? row.replacement : '',
    }))
    .filter((row) => row.pattern.length > 0)

  if (!normalizedRows.length) {
    appStore.addNotification({
      type: 'warning',
      message: '有効なパターンがありません',
      duration: 3000,
    })
    return
  }

  regexTableDialogOpen.value = false

  try {
    const caseInsensitive = payload.options?.caseInsensitive ?? false
    const multiline = payload.options?.multiline ?? false
    let inserted = 0
    for (const row of normalizedRows) {
      const params: Record<string, any> = {
        ...(context.template.params ?? {}),
        pattern: row.pattern,
        replacement: row.replacement,
      }
      if (caseInsensitive) {
        params.case_insensitive = true
      } else {
        delete params.case_insensitive
      }
      if (multiline) {
        params.multiline = true
      } else {
        delete params.multiline
      }
      await finalizeStepInsertion(
        {
          ...context.template,
          params,
        },
        { notify: false }
      )
      inserted += 1
    }

    if (inserted > 0) {
      appStore.addNotification({
        type: 'success',
        message: `${inserted} 件の正規表現置換ステップを追加しました`,
        duration: 3000,
      })
    }
  } catch (error) {
    appStore.addNotification({
      type: 'error',
      message: `ステップの追加に失敗しました: ${error}`,
      duration: 4000,
    })
  } finally {
    resetRegexTableDialog()
  }
}

function handleRemoveStep(stepId: string) {
  pipelineSteps.value = pipelineSteps.value.filter((step) => step.id !== stepId)
}

function handleToggleStep(payload: { stepId: string; enabled: boolean }) {
  const target = pipelineSteps.value.find((step) => step.id === payload.stepId)
  if (target) {
    target.enabled = payload.enabled
  }
}

function moveStep(stepId: string, direction: 'up' | 'down') {
  const index = pipelineSteps.value.findIndex((step) => step.id === stepId)
  if (index === -1) return
  const nextIndex = direction === 'up' ? index - 1 : index + 1
  if (nextIndex < 0 || nextIndex >= pipelineSteps.value.length) return
  const swapped = [...pipelineSteps.value]
  ;[swapped[index], swapped[nextIndex]] = [swapped[nextIndex], swapped[index]]
  pipelineSteps.value = swapped
}

function handleMoveUp(stepId: string) {
  moveStep(stepId, 'up')
}

function handleMoveDown(stepId: string) {
  moveStep(stepId, 'down')
}

async function handleExecutePipeline() {
  if (!activeTab.value) {
    appStore.addNotification({
      type: 'info',
      message: '実行するファイルを開いてください',
      duration: 3000,
    })
    return
  }

  const enabledSteps = pipelineSteps.value.filter((step) => step.enabled !== false)
  if (!enabledSteps.length) {
    appStore.addNotification({
      type: 'warning',
      message: '有効なステップがありません',
      duration: 3000,
    })
    return
  }

  const { transformSteps, exportSteps } = splitPipelineSteps(enabledSteps)
  let workingContent: string | null = activeTab.value.content
  if (transformSteps.length) {
    const result = await execute(activeTab.value.content, transformSteps, {
      projectRoot: projectRoot.value,
    })
    if (result) {
      pipelineResult.value = result
      workingContent = result.output
    } else {
      return
    }
  }

  if (exportSteps.length) {
    await runExportSteps(exportSteps, workingContent)
  }
}

async function handleExecuteStep(stepId: string) {
  if (!activeTab.value) return
  const step = pipelineSteps.value.find((s) => s.id === stepId)
  if (!step) return
  if (step.type === 'export_file') {
    const content = pipelineResult.value?.output ?? activeTab.value.content
    await runExportSteps([step], content)
    return
  }
  const result = await preview(activeTab.value.content, [step], {
    projectRoot: projectRoot.value,
  })
  if (result) {
    pipelineResult.value = result
  }
}

function handleResetPipeline() {
  pipelineSteps.value = []
  pipelineResult.value = null
  reset()
}

function handleExportPathInput(value: string) {
  const step = selectedPipelineStep.value
  if (!step || step.type !== 'export_file') return
  ensureStepStructure(step)
  updateStepParams(step.id, { path: value })
}

async function handleBrowseExportPath() {
  const step = selectedPipelineStep.value
  if (!step || step.type !== 'export_file') return
  ensureStepStructure(step)
  const params = normalizeStepParams(step.params)
  const defaultPath =
    (typeof params.path === 'string' && params.path.trim()) || buildDefaultExportPath(step)
  const selected = await selectSavePath('書き出し先を選択してください', defaultPath)
  if (selected) {
    updateStepParams(step.id, { path: selected, ask_path: false })
  }
}

function handleToggleExportAskPath(value: boolean | null) {
  const step = selectedPipelineStep.value
  if (!step || step.type !== 'export_file') return
  ensureStepStructure(step)
  updateStepParams(step.id, { ask_path: Boolean(value) })
}

function handleToggleExportBackup(value: boolean | null) {
  const step = selectedPipelineStep.value
  if (!step || step.type !== 'export_file') return
  ensureStepStructure(step)
  updateStepParams(step.id, { create_backup: Boolean(value) })
}

function handleAddInputEntry() {
  const step = selectedPipelineStep.value
  if (!step) return
  ensureStepStructure(step)
  step.inputs = [...(step.inputs ?? []), '']
}

function handleInputChange(index: number, value: string) {
  const step = selectedPipelineStep.value
  if (!step) return
  ensureStepStructure(step)
  const inputs = [...(step.inputs ?? [])]
  inputs[index] = value
  step.inputs = inputs
}

function handleRemoveInputEntry(index: number) {
  const step = selectedPipelineStep.value
  if (!step) return
  ensureStepStructure(step)
  const inputs = [...(step.inputs ?? [])]
  inputs.splice(index, 1)
  step.inputs = inputs.length ? inputs : ['']
}

function handleUpdateOutput(index: number, key: keyof PipelineArtifact, value: string) {
  const step = selectedPipelineStep.value
  if (!step || !step.outputs) return
  ensureStepStructure(step)
  const outputs = [...(step.outputs ?? [])]
  const target = outputs[index]
  if (!target) return
  target[key] = value
  step.outputs = outputs
}

function handleAddOutput() {
  const step = selectedPipelineStep.value
  if (!step) return
  ensureStepStructure(step)
  const outputs = step.outputs ?? []
  step.outputs = [...outputs, createDefaultOutput(step, outputs.length)]
}

function handleRemoveOutput(index: number) {
  const step = selectedPipelineStep.value
  if (!step || !step.outputs) return
  ensureStepStructure(step)
  const outputs = [...step.outputs]
  outputs.splice(index, 1)
  step.outputs = outputs.length ? outputs : [createDefaultOutput(step)]
}

function handleTabChange(tabId: string | null) {
  fileStore.setActiveTab(tabId)
}

function handleContentChange(payload: { tabId: string; content: string }) {
  fileStore.updateTabContent(payload.tabId, payload.content)
}

function handleSave(tabId: string) {
  fileStore.saveTab(tabId)
}

function handleRun(tabId: string) {
  fileStore.setActiveTab(tabId)
  handleExecutePipeline()
}

function handleCloseTab(tabId: string) {
  const tab = openedTabs.value.find((t) => t.id === tabId)
  if (!tab) return
  if (tab.saved) {
    fileStore.closeTab(tabId)
    return
  }
  pendingCloseTabId.value = tabId
  closeTabDialogOpen.value = true
}

function handleCursor(payload: { tabId: string; line: number; column: number }) {
  fileStore.updateCursor(payload.tabId, {
    lineNumber: payload.line,
    column: payload.column,
  })
}

function handleSelectNode(node: FileNode) {
  fileStore.selectNode(node.id)
}

async function handleOpenNode(node: FileNode) {
  fileStore.selectNode(node.id)
  if (node.kind === 'file') {
    await fileStore.openNode(node.id)
  }
}

async function handleToggleNode(node: FileNode) {
  const isExpanded = expandedNodeIds.value.has(node.id)
  if (!isExpanded && node.kind === 'dir') {
    await fileStore.ensureChildrenLoaded(node.id)
  }
  fileStore.toggleNode(node.id)
}

function handleRefreshTree() {
  fileStore.refreshTree()
}

function handleSearch(term: string) {
  fileStore.setSearch(term)
}

async function handleCreateFile(parentPath: string) {
  const fileName = window.prompt(
    '作成するファイル名を入力してください (例: memo.txt / memo.csv)',
    'new_file.txt'
  )
  if (!fileName) return
  const normalizedName = ensurePathHasExtension(fileName, { allowChoice: true })
  if (!normalizedName) return
  await fileStore.createChildFile(parentPath, normalizedName)
}

async function handleCreateDirectory(parentPath: string) {
  const dirName = window.prompt('作成するディレクトリ名を入力してください')
  if (!dirName) return
  await fileStore.createChildDirectory(parentPath, dirName)
}

async function handleRename(node: FileNode) {
  const newName = window.prompt('新しい名前を入力してください', node.name)
  if (!newName || newName === node.name) return
  const parent = await dirname(node.path)
  const targetPath = await join(parent, newName)
  await fileStore.renamePath(node.path, targetPath)
}

function handleDelete(node: FileNode) {
  if (deleteDialogOpen.value) return
  deleteTarget.value = node
  deleteDialogOpen.value = true
}

async function confirmDelete() {
  if (!deleteTarget.value) return
  const targetPath = deleteTarget.value.path
  deleteDialogOpen.value = false
  deleteTarget.value = null
  try {
    await fileStore.deletePath(targetPath)
  } catch (error) {
    console.error('deletePath failed', error)
    appStore.addNotification({
      type: 'error',
      message: `削除に失敗しました: ${error}`,
      duration: 4000,
    })
  }
}

function cancelDelete() {
  deleteDialogOpen.value = false
  deleteTarget.value = null
}

function cancelCloseTab() {
  closeTabDialogOpen.value = false
  pendingCloseTabId.value = null
}

async function closeTabAndSave() {
  if (!pendingCloseTabId.value) return
  const success = await fileStore.saveTab(pendingCloseTabId.value)
  if (success) {
    fileStore.closeTab(pendingCloseTabId.value)
    pendingCloseTabId.value = null
    closeTabDialogOpen.value = false
  }
}

function closeTabDiscard() {
  if (!pendingCloseTabId.value) return
  fileStore.closeTab(pendingCloseTabId.value)
  pendingCloseTabId.value = null
  closeTabDialogOpen.value = false
}

async function handleChangeRoot() {
  const selected = await selectDirectory(
    'プロジェクトルートのパスを選択または入力してください',
    projectRoot.value || rootPath.value || undefined
  )
  if (!selected) return
  await applyWorkspaceRoot(selected)
  appStore.addNotification({
    type: 'success',
    message: 'プロジェクトルートを切り替えました',
    duration: 2000,
  })
}

async function handleCreateProject() {
  const selected = await selectDirectory(
    '新規プロジェクトのルートを選択または入力してください',
    projectRoot.value || rootPath.value || undefined
  )
  if (!selected) return
  const exists = await FileAPI.fileExists(selected)
  if (!exists.success) {
    appStore.addNotification({
      type: 'error',
      message: `ディレクトリ確認に失敗しました: ${exists.error}`,
      duration: 4000,
    })
    return
  }
  if (!exists.data) {
    await fileStore.createProjectRoot(selected)
  }
  await applyWorkspaceRoot(selected)
  appStore.addNotification({
    type: 'success',
    message: 'プロジェクトを読み込みました',
    duration: 2000,
  })
}

async function handleCreateEmptyFile() {
  const defaultPath = projectRoot.value ? `${projectRoot.value}/input/new_file.txt` : undefined
  const fullPath = await selectSavePath('作成するファイルのパスを選択または入力してください', defaultPath)
  if (!fullPath) return

  const result = await FileAPI.writeFile(fullPath, '', { createBackup: false })
  if (!result.success) {
    appStore.addNotification({
      type: 'error',
      message: `ファイル作成に失敗しました: ${result.error}`,
      duration: 4000,
    })
    return
  }

  await fileStore.refreshTree()
  await fileStore.openFile(fullPath)
  fileStore.selectNode(fullPath)

  appStore.addNotification({
    type: 'success',
    message: `ファイルを作成しました: ${fullPath}`,
    duration: 3000,
  })
}

async function handleGenerateYaml() {
  try {
    await projectStore.generateFromHistory()
    appStore.addNotification({
      type: 'success',
      message: 'historyからproject.yamlを生成しました',
      duration: 3000,
    })
  } catch (error) {
    appStore.addNotification({
      type: 'error',
      message: `YAML生成に失敗しました: ${error}`,
      duration: 4000,
    })
  }
}

async function handleDryRun() {
  if (!projectRoot.value) {
    appStore.addNotification({
      type: 'warning',
      message: 'プロジェクトルートを設定してください',
      duration: 3000,
    })
    return
  }
  await runPipeline(projectRoot.value, { dryRun: true })
  appStore.addNotification({
    type: 'info',
    message: 'dry-run を実行しました。processed/ を確認してください',
    duration: 3000,
  })
}

async function handleApplyPipeline() {
  if (!projectRoot.value) return
  await runPipeline(projectRoot.value, { dryRun: false })
  appStore.addNotification({
    type: 'success',
    message: 'パイプラインを適用しました',
    duration: 3000,
  })
}

const menuActionHandlers: Record<MenuAction, () => void | Promise<void>> = {
  'file:new': handleCreateEmptyFile,
  'file:save': async () => {
    await fileStore.saveActiveTab()
  },
  'file:close': () => {
    if (activeTab.value) {
      handleCloseTab(activeTab.value.id)
    }
  },
  'project:new': handleCreateProject,
  'project:select': handleChangeRoot,
  'project:generate': handleGenerateYaml,
  'pipeline:dry-run': handleDryRun,
  'pipeline:apply': handleApplyPipeline,
  'pipeline:execute': handleExecutePipeline,
  'pipeline:reset': handleResetPipeline,
  'tree:refresh': handleRefreshTree,
}

async function handleMenuAction(action: MenuAction) {
  const handler = menuActionHandlers[action]
  if (!handler) return
  await handler()
}
</script>

<template>
  <v-container
    fluid
    class="workspace-container pa-4"
    :style="workspaceFontStyle"
  >
    <div class="workspace-topbar">
      <div class="workspace-menubar elevation-2">
        <v-menu
          v-for="group in menuGroups"
          :key="group.label"
          open-on-hover
          close-on-content-click
          transition="fade-transition"
        >
          <template #activator="{ props }">
            <v-btn
              v-bind="props"
              variant="text"
              density="comfortable"
              class="menu-activator"
            >
              {{ group.label }}
            </v-btn>
          </template>
          <v-list class="menu-dropdown">
            <template
              v-for="entry in group.entries"
              :key="isMenuDivider(entry) ? entry.id : entry.action"
            >
              <v-divider
                v-if="isMenuDivider(entry)"
                class="menu-divider"
              />
              <v-list-item
                v-else
                class="menu-item"
                :disabled="isMenuEntryDisabled(entry)"
                @click="handleMenuAction(entry.action)"
              >
                <template #prepend>
                  <v-icon
                    v-if="entry.icon"
                    size="16"
                    class="me-2"
                  >
                    {{ entry.icon }}
                  </v-icon>
                </template>
                <v-list-item-title>{{ entry.label }}</v-list-item-title>
                <template #append>
                  <span
                    v-if="entry.shortcut"
                    class="menu-shortcut"
                  >
                    {{ entry.shortcut }}
                  </span>
                </template>
              </v-list-item>
            </template>
          </v-list>
        </v-menu>
      </div>
      <div class="workspace-toolbar elevation-1">
        <div class="toolbar-left">
          <div class="workspace-title">ファイルパイプラインワークスペース</div>
          <p class="workspace-subtitle">
            ファイルツリー・Monaco・Rustパイプラインを横断する 3 ペイン IDE
          </p>
        </div>
        <div class="toolbar-actions">
          <v-btn
            color="secondary"
            variant="outlined"
            size="small"
            class="toolbar-btn"
            @click="handleCreateProject"
          >
            新規プロジェクト
          </v-btn>
          <v-btn
            color="secondary"
            variant="outlined"
            size="small"
            class="toolbar-btn"
            @click="handleChangeRoot"
          >
            プロジェクト選択
          </v-btn>
          <v-btn
            color="secondary"
            variant="text"
            size="small"
            class="toolbar-btn"
            @click="handleCreateEmptyFile"
          >
            新規ファイル
          </v-btn>
          <v-btn
            color="secondary"
            variant="text"
            size="small"
            class="toolbar-btn"
            @click="handleGenerateYaml"
          >
            YAML生成
          </v-btn>
          <v-divider vertical class="toolbar-divider" />
          <v-btn
            color="primary"
            variant="outlined"
            size="small"
            class="toolbar-btn"
            :loading="runnerRunning"
            @click="handleDryRun"
          >
            dry-run
          </v-btn>
          <v-btn
            color="primary"
            variant="tonal"
            size="small"
            class="toolbar-btn"
            :loading="runnerRunning"
            @click="handleApplyPipeline"
          >
            Apply
          </v-btn>
        </div>
      </div>
    </div>
    <div class="workspace-header">
      <v-row class="mb-4" v-if="projectRoot">
        <v-col cols="12" md="6">
          <v-card elevation="2">
            <v-card-title>プロジェクト情報</v-card-title>
            <v-card-text>
              <div class="text-caption">Root</div>
              <div class="mb-2 font-mono">{{ projectRoot }}</div>
              <div class="text-caption">最新YAML</div>
              <pre class="yaml-preview">{{ lastGeneratedYaml || '未生成' }}</pre>
            </v-card-text>
          </v-card>
        </v-col>
        <v-col cols="12" md="6">
          <v-card elevation="2">
            <v-card-title>Runner Report</v-card-title>
            <v-card-text v-if="runnerReport">
              <div>開始: {{ runnerReport.started_at }}</div>
              <div>終了: {{ runnerReport.finished_at }}</div>
              <div>対象ファイル: {{ runnerReport.files_total }}</div>
              <div>成功: {{ runnerReport.success }} / 失敗: {{ runnerReport.failed }}</div>
              <div class="text-caption">ログ: {{ runnerReport.logs_path }}</div>
            </v-card-text>
            <v-card-text v-else>
              まだ実行されていません
            </v-card-text>
          </v-card>
        </v-col>
      </v-row>
    </div>

    <div class="workspace-body">
      <v-row class="workspace-row" align="stretch">
        <v-col cols="12" md="2" lg="2" xl="2" class="panel-column left-pane">
          <file-tree-panel
            class="fill-card"
            :root-path="rootPath"
            :nodes="treeChildren"
            :meta="treeMeta"
            :selected-id="selectedNodeId"
            :expanded-ids="expandedList"
            :loading="loadingTree"
            :search-term="searchTerm"
            @refresh="handleRefreshTree"
            @select="handleSelectNode"
            @open="handleOpenNode"
            @toggle="handleToggleNode"
            @create-file="handleCreateFile"
            @create-directory="handleCreateDirectory"
            @rename="handleRename"
            @delete="handleDelete"
            @search="handleSearch"
          />
        </v-col>

        <v-col cols="12" md="8" lg="8" xl="8" class="panel-column center-pane">
          <div class="editor-pane fill-card">
            <v-tabs
              v-model="editorPaneTab"
              density="comfortable"
              class="editor-pane-tabs"
            >
              <v-tab value="editor">Editor</v-tab>
              <v-tab value="preview">Preview</v-tab>
            </v-tabs>
            <v-window v-model="editorPaneTab" class="editor-pane-window">
              <v-window-item value="editor" class="editor-pane-item">
                <text-editor-panel
                  class="fill-card"
                  :tabs="openedTabs"
                  :active-tab-id="activeTabId"
                  :busy="running"
                  @update:active-tab-id="handleTabChange"
                  @change:content="handleContentChange"
                  @save="handleSave"
                  @run="handleRun"
                  @close="handleCloseTab"
                  @cursor="handleCursor"
                />
                <div class="status-bar-wrapper">
                  <status-bar :active-tab="activeTab" />
                </div>
              </v-window-item>
              <v-window-item value="preview" class="editor-pane-item">
                <div class="editor-preview-panel">
                  <div class="preview-quick-steps">
                    <div class="section-header">
                      <span>Quick Steps</span>
                      <v-btn
                        variant="text"
                        size="small"
                        prepend-icon="mdi-view-list"
                        @click="handleAddStep"
                      >
                        ライブラリ
                      </v-btn>
                    </div>
                    <div class="quick-step-chips">
                      <v-chip
                        v-for="item in previewQuickSteps"
                        :key="item.label"
                        size="small"
                        variant="outlined"
                        prepend-icon="mdi-plus"
                        @click="handleQuickStepInsert(item.step)"
                      >
                        {{ item.label }}
                      </v-chip>
                    </div>
                  </div>
                  <div class="preview-controls">
                    <v-select
                      :items="stepSelectItems"
                      v-model="selectedPipelineStepId"
                      density="comfortable"
                      hide-details
                      label="対象ステップ"
                      :disabled="!pipelineSteps.length"
                    />
                    <div class="preview-mode-buttons">
                      <v-btn
                        variant="text"
                        size="small"
                        prepend-icon="mdi-arrow-left"
                        :color="previewMode === 'before' ? 'primary' : undefined"
                        @click="previewMode = 'before'"
                      >
                        Before
                      </v-btn>
                      <v-btn
                        variant="text"
                        size="small"
                        :color="previewMode === 'diff' ? 'primary' : undefined"
                        @click="previewMode = 'diff'"
                      >
                        Diff
                      </v-btn>
                      <v-btn
                        variant="text"
                        size="small"
                        append-icon="mdi-arrow-right"
                        :color="previewMode === 'after' ? 'primary' : undefined"
                        @click="previewMode = 'after'"
                      >
                        After
                      </v-btn>
                    </div>
                  </div>
                  <div class="preview-summary">
                    <span>Before: {{ previewStepLabels.beforeLabel }}</span>
                    <span>After: {{ previewStepLabels.afterLabel }}</span>
                  </div>
                  <div class="preview-body">
                    <v-progress-linear
                      v-if="previewLoading"
                      indeterminate
                      color="primary"
                      class="mb-3"
                    />
                    <v-alert
                      v-else-if="previewError"
                      type="error"
                      variant="tonal"
                      density="compact"
                      class="mb-3"
                    >
                      {{ previewError }}
                    </v-alert>
                    <v-alert
                      v-else-if="!activeTab"
                      type="info"
                      variant="tonal"
                      density="compact"
                    >
                      エディタでファイルを開いてプレビューを取得してください。
                    </v-alert>
                    <v-alert
                      v-else-if="!pipelineSteps.length"
                      type="info"
                      variant="tonal"
                      density="compact"
                    >
                      パイプラインにステップを追加するとプレビューできます。
                    </v-alert>
                    <template v-else-if="previewMode === 'diff'">
                      <div class="diff-output-block" v-html="previewDiffHtml"></div>
                    </template>
                    <template v-else>
                      <div class="preview-text-panel">
                        <div class="preview-text-header">
                          {{ previewMode === 'before' ? 'Before' : 'After' }}
                        </div>
                        <pre class="output-block preview-output-block">
{{ previewMode === 'before' ? previewStepBefore : previewStepAfter }}
                        </pre>
                      </div>
                    </template>
                  </div>
                </div>
              </v-window-item>
            </v-window>
          </div>
        </v-col>

        <v-col cols="12" md="2" lg="2" xl="2" class="panel-column right-pane">
          <div class="step-nav-bar">
            <div class="step-nav-scroll">
              <button
                v-for="item in stepNavigationItems"
                :key="item.id"
                type="button"
                class="step-nav-item"
                :class="{
                  active: item.id === selectedPipelineStepId,
                  disabled: item.enabled === false,
                }"
                @click="handleInspectStep(item.id)"
              >
                <span class="step-nav-index">Step {{ item.index }}</span>
                <span class="step-nav-label">{{ item.label }}</span>
              </button>
            </div>
            <div class="step-nav-actions">
              <v-btn
                icon="mdi-plus"
                variant="text"
                size="small"
                @click="handleAddStep"
              />
              <v-btn
                icon="mdi-delete"
                variant="text"
                size="small"
                :disabled="!selectedPipelineStepId"
                @click="selectedPipelineStepId && handleRemoveStep(selectedPipelineStepId)"
              />
            </div>
          </div>

          <v-tabs v-model="rightPaneTab" density="comfortable" class="right-pane-tabs">
            <v-tab value="steps">Steps</v-tab>
            <v-tab value="history">History</v-tab>
          </v-tabs>

          <v-window v-model="rightPaneTab" class="right-pane-window">
            <v-window-item value="steps" class="right-pane-item">
              <div class="steps-pane">
                <pipeline-panel
                  class="embedded-panel"
                  :steps="pipelineSteps"
                  :running="running"
                  :current-step-index="-1"
                  @add-step="handleAddStep"
                  @execute="handleExecutePipeline"
                  @execute-step="handleExecuteStep"
                  @toggle-step="handleToggleStep"
                  @move-up="handleMoveUp"
                  @move-down="handleMoveDown"
                  @remove-step="handleRemoveStep"
                  @reset="handleResetPipeline"
                  @inspect-step="handleInspectStep"
                />

                <v-card class="pipeline-inspector" elevation="2">
                  <v-card-title class="text-subtitle-1 d-flex justify-space-between align-center">
                    <span>ステップ詳細</span>
                    <v-chip
                      v-if="isInputOnlyStep"
                      size="x-small"
                      color="info"
                      variant="tonal"
                    >
                      Input only
                    </v-chip>
                    <v-chip
                      v-else-if="isExportStep"
                      size="x-small"
                      color="primary"
                      variant="tonal"
                    >
                      Export
                    </v-chip>
                  </v-card-title>
                  <v-card-text v-if="selectedPipelineStep">
                    <div class="inspector-section type-section">
                      <div class="inspector-label">タイプ</div>
                      <div class="inspector-type">{{ selectedPipelineStep.type }}</div>
                    </div>
                    <v-text-field
                      v-model="selectedStepName"
                      label="ステップ名"
                      density="comfortable"
                      hide-details
                    />
                    <v-combobox
                      v-model="selectedStepTags"
                      label="タグ"
                      density="comfortable"
                      multiple
                      chips
                      hide-details
                      clearable
                    />
                    <v-textarea
                      v-model="selectedStepNotes"
                      label="メモ"
                      density="comfortable"
                      hide-details
                      rows="2"
                      auto-grow
                    />

                    <v-divider class="my-3" />

                    <div class="inspector-section">
                      <div class="section-header">
                        <span>パイプライン設定</span>
                      </div>
                      <v-select
                        :items="PIPELINE_INPUT_MODE_ITEMS"
                        item-title="title"
                        item-value="value"
                        label="入力モード"
                        density="comfortable"
                        hide-details
                        v-model="selectedInputMode"
                      />
                      <template v-if="selectedInputMode === 'artifact'">
                        <v-autocomplete
                          v-model="selectedInputSource"
                          :items="artifactSelectItems"
                          label="参照アーティファクト"
                          density="comfortable"
                          hide-details
                          clearable
                          item-title="title"
                          item-value="value"
                        />
                      </template>
                      <template v-else-if="selectedInputMode === 'project'">
                        <v-autocomplete
                          v-model="selectedInputSource"
                          :items="projectEntrySelectItems"
                          label="参照ファイル/フォルダ"
                          density="comfortable"
                          hide-details
                          clearable
                          item-title="title"
                          item-value="value"
                        />
                      </template>
                      <v-text-field
                        v-else
                        v-model="selectedInputSource"
                        label="外部パス"
                        density="comfortable"
                        hide-details
                      />
                    </div>

                    <div class="inspector-section">
                      <div class="section-header">
                        <span>インプット ({{ selectedPipelineStep.inputs?.length || 0 }})</span>
                        <v-btn
                          size="x-small"
                          variant="text"
                          prepend-icon="mdi-plus"
                          @click="handleAddInputEntry"
                        >
                          追加
                        </v-btn>
                      </div>
                      <v-combobox
                        v-model="selectedStepInputsProxy"
                        label="候補から追加"
                        density="comfortable"
                        hide-details
                        multiple
                        chips
                        clearable
                        :items="inputSuggestionItems"
                        item-title="title"
                        item-value="value"
                      />
                      <div
                        v-for="(input, index) in selectedPipelineStep.inputs"
                        :key="`input-${index}`"
                        class="io-row"
                      >
                        <v-text-field
                          :label="`Input #${index + 1}`"
                          density="comfortable"
                          hide-details
                          :model-value="input"
                          @update:model-value="(val: string) => handleInputChange(index, val)"
                        />
                        <v-btn
                          icon="mdi-delete"
                          variant="text"
                          size="small"
                          :disabled="(selectedPipelineStep.inputs?.length ?? 0) <= 1"
                          @click="handleRemoveInputEntry(index)"
                        />
                      </div>
                    </div>

                    <div class="inspector-section">
                      <div class="section-header">
                        <span>アウトプット ({{ selectedPipelineStep.outputs?.length || 0 }})</span>
                        <v-btn
                          size="x-small"
                          variant="text"
                          prepend-icon="mdi-plus"
                          @click="handleAddOutput"
                        >
                          追加
                        </v-btn>
                      </div>
                      <div
                        v-for="(output, index) in selectedPipelineStep.outputs"
                        :key="`${output.id}-${index}`"
                        class="io-row output-row"
                      >
                        <v-text-field
                          :label="`Output ID #${index + 1}`"
                          density="comfortable"
                          hide-details
                          :model-value="output.id"
                          @update:model-value="(val: string) => handleUpdateOutput(index, 'id', val)"
                        />
                        <v-text-field
                          label="Slot"
                          density="comfortable"
                          hide-details
                          :model-value="output.slot"
                          @update:model-value="(val: string) => handleUpdateOutput(index, 'slot', val)"
                        />
                        <v-text-field
                          label="Label"
                          density="comfortable"
                          hide-details
                          :model-value="output.label"
                          @update:model-value="(val: string) => handleUpdateOutput(index, 'label', val)"
                        />
                        <v-text-field
                          label="Pattern"
                          density="comfortable"
                          hide-details
                          :model-value="output.pattern"
                          @update:model-value="(val: string) => handleUpdateOutput(index, 'pattern', val)"
                        />
                        <v-text-field
                          label="Description"
                          density="comfortable"
                          hide-details
                          :model-value="output.description"
                          @update:model-value="(val: string) => handleUpdateOutput(index, 'description', val)"
                        />
                        <v-btn
                          icon="mdi-delete"
                          variant="text"
                          size="small"
                          :disabled="(selectedPipelineStep.outputs?.length ?? 0) <= 1"
                          @click="handleRemoveOutput(index)"
                        />
                      </div>
                    </div>

                    <template v-if="isExportStep">
                      <v-divider class="my-3" />
                      <div class="inspector-section">
                        <div class="section-header">エクスポート設定</div>
                        <v-text-field
                          label="書き出し先パス"
                          density="comfortable"
                          hide-details
                          :model-value="selectedExportPath"
                          @update:model-value="handleExportPathInput"
                        />
                        <v-btn
                          size="small"
                          variant="outlined"
                          class="mt-2"
                          prepend-icon="mdi-folder"
                          @click="handleBrowseExportPath"
                        >
                          参照...
                        </v-btn>
                        <v-switch
                          class="mt-2"
                          hide-details
                          inset
                          :model-value="selectedExportAskPath"
                          @update:model-value="handleToggleExportAskPath"
                          label="実行時に保存先を確認"
                        />
                        <v-switch
                          class="mt-1"
                          hide-details
                          inset
                          :model-value="selectedExportBackup"
                          @update:model-value="handleToggleExportBackup"
                          label="バックアップを作成"
                        />
                      </div>
                    </template>

                    <v-divider class="my-3" />
                    <div class="inspector-section">
                      <div class="inspector-label">パラメータ</div>
                      <pre class="params-preview">
{{ formattedSelectedStepParams }}
                      </pre>
                    </div>
                  </v-card-text>
                  <v-card-text v-else>
                    ステップを選択すると詳細が表示されます。
                  </v-card-text>
                </v-card>
              </div>
            </v-window-item>

            <v-window-item value="history" class="right-pane-item">
              <pipeline-history-panel
                class="history-panel-wrapper"
                :entries="pipelineHistory"
                :loading="historyLoading"
                :error="historyError"
                @refresh="refreshPipelineHistory"
                @insert-step="handleInsertHistoryStep"
              />
            </v-window-item>
          </v-window>
        </v-col>
      </v-row>
    </div>
  </v-container>

  <v-dialog v-model="deleteDialogOpen" max-width="360">
    <v-card>
      <v-card-title class="text-h6">削除の確認</v-card-title>
      <v-card-text>
        <div>{{ deleteTarget?.name || '選択済みアイテム' }} を削除しますか?</div>
        <div class="delete-dialog-note">
          この操作は取り消せません。
        </div>
      </v-card-text>
      <v-card-actions class="justify-end">
        <v-btn variant="text" @click="cancelDelete">
          キャンセル
        </v-btn>
        <v-btn color="error" variant="tonal" @click="confirmDelete">
          削除
        </v-btn>
      </v-card-actions>
    </v-card>
  </v-dialog>

  <v-dialog v-model="closeTabDialogOpen" max-width="420">
    <v-card>
      <v-card-title class="text-h6">保存しますか？</v-card-title>
      <v-card-text>
        <div>
          {{ pendingCloseTab?.name || 'このタブ' }} には保存されていない変更があります。
        </div>
        <div class="close-dialog-note">
          保存して閉じるか、保存せずに閉じるかを選択してください。
        </div>
      </v-card-text>
      <v-card-actions class="justify-end flex-wrap">
        <v-btn variant="text" @click="cancelCloseTab">キャンセル</v-btn>
        <v-btn variant="text" color="error" @click="closeTabDiscard">
          保存せずに閉じる
        </v-btn>
        <v-btn color="primary" variant="tonal" @click="closeTabAndSave">
          保存して閉じる
        </v-btn>
      </v-card-actions>
    </v-card>
  </v-dialog>

  <regex-replace-menu
    v-model="showRegexMenu"
    :source-label="regexMenuSourceLabel"
    @select="handleRegexMenuSelect"
    @close="closeRegexMenu"
  />

  <regex-table-editor-dialog
    v-model="regexTableDialogOpen"
    :mode="regexTableMode"
    :initial-rows="regexTableInitialRows"
    :source-label="regexWorkflowSourceLabel"
    @submit="handleRegexTableSubmit"
    @close="handleRegexTableClose"
  />

  <input
    ref="csvFileInputRef"
    type="file"
    accept=".csv,.tsv,.txt"
    class="d-none"
    @change="handleCsvFileSelection"
  />

  <pipeline-step-library
    v-model="showStepLibrary"
    :templates="stepTemplates"
    :available-artifacts="availableArtifacts"
    :project-root="projectRoot"
    :project-entries="projectEntries"
    :import-external="importExternalEntries"
    enable-custom-entry
    @create-step="handleCreateStep"
    @request-custom="handleCustomStepRequest"
    @close="closeStepLibrary"
  />
</template>

<style scoped>
.workspace-container {
  width: 100%;
  max-width: 100%;
  height: 100vh;
  display: flex;
  flex-direction: column;
  overflow: hidden;
  background: #f7f8fb;
  color: #1f1f23;
}

.workspace-topbar {
  display: flex;
  flex-direction: column;
  gap: 12px;
  margin-bottom: 16px;
}

.workspace-menubar {
  display: flex;
  align-items: center;
  gap: 4px;
  padding: 0 12px;
  height: 36px;
  border-radius: 6px;
  border: 1px solid rgba(20, 20, 20, 0.08);
  background: #ffffff;
  box-shadow: 0 2px 6px rgba(15, 15, 15, 0.08);
}

.menu-activator {
  text-transform: none;
  min-width: auto;
  font-size: 0.85rem;
  color: #3b4454;
}

.menu-activator:hover {
  background: rgba(59, 68, 84, 0.1);
}

.menu-dropdown {
  min-width: 220px;
}

.menu-item {
  min-height: 34px;
}

.menu-shortcut {
  font-family: 'JetBrains Mono', 'Fira Code', monospace;
  font-size: 0.75rem;
  color: rgba(60, 70, 90, 0.7);
}

.menu-divider {
  margin: 4px 0;
  opacity: 0.2;
}

.workspace-toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 24px;
  padding: 12px 18px;
  border-radius: 8px;
  border: 1px solid rgba(20, 20, 20, 0.08);
  background: #ffffff;
  box-shadow: 0 2px 12px rgba(15, 15, 15, 0.06);
}

.toolbar-left {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.workspace-title {
  font-size: 1.15rem;
  font-weight: 600;
  color: #222531;
}

.workspace-subtitle {
  font-size: 0.85rem;
  margin: 0;
  color: rgba(40, 48, 70, 0.8);
}

.toolbar-actions {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 8px;
}

.toolbar-btn {
  text-transform: none;
}

.toolbar-divider {
  height: 28px;
  opacity: 0.4;
}

.workspace-header {
  flex: 0 0 auto;
}

.workspace-header,
.workspace-header * {
  user-select: none;
  -webkit-user-select: none;
  -ms-user-select: none;
  -webkit-app-region: no-drag !important;
}

.workspace-body {
  flex: 1;
  min-height: 0;
  overflow: hidden;
}

.workspace-row {
  height: 100%;
}

.panel-column {
  display: flex;
  flex-direction: column;
  height: 100%;
  min-height: 0;
  gap: 12px;
}

.fill-card {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
}

.gap-2 {
  gap: 8px;
}

.right-pane {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

@media (min-width: 1280px) {
  .workspace-row {
    flex-wrap: nowrap;
  }

  .workspace-row > * {
    min-width: 0;
  }

  .left-pane {
    flex: 0 0 260px !important;
    max-width: 260px !important;
  }

  .right-pane {
    flex: 0 0 320px !important;
    max-width: 320px !important;
  }

  .center-pane {
    flex: 1 1 auto !important;
    max-width: none !important;
    min-width: 0;
  }
}

.editor-pane {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.editor-pane-tabs {
  flex: 0 0 auto;
}

.editor-pane-window {
  flex: 1;
  display: flex;
}

.editor-pane-item {
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: 8px;
  width: 100%;
}

.editor-pane-item > * {
  width: 100%;
}

.right-pane-window {
  flex: 1;
  display: flex;
}

.right-pane-item {
  flex: 1;
  display: flex;
  flex-direction: column;
}

.step-nav-bar {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.step-nav-scroll {
  display: flex;
  gap: 8px;
  overflow-x: auto;
  padding-bottom: 4px;
}

.step-nav-item {
  border: 1px solid rgba(20, 20, 20, 0.12);
  border-radius: 8px;
  padding: 6px 10px;
  background: #fff;
  min-width: 120px;
  display: flex;
  flex-direction: column;
  gap: 2px;
  cursor: pointer;
  transition: all 0.2s ease;
  outline: none;
}

.step-nav-item.active {
  border-color: #3f51b5;
  background: rgba(63, 81, 181, 0.1);
}

.step-nav-item.disabled {
  opacity: 0.5;
}

.step-nav-index {
  font-size: 0.75rem;
  color: rgba(0, 0, 0, 0.6);
}

.step-nav-actions {
  display: flex;
  justify-content: flex-end;
  gap: 4px;
}

:deep(.pipeline-panel.embedded-panel) {
  box-shadow: none;
  background: transparent;
  border: 1px solid rgba(20, 20, 20, 0.08);
}

.right-pane-tabs {
  margin-bottom: 8px;
}

.pipeline-inspector {
  border: 1px solid rgba(20, 20, 20, 0.08);
  flex: 1;
  display: flex;
  flex-direction: column;
  min-height: 0;
}

.pipeline-inspector :deep(.v-card-text) {
  flex: 1;
  overflow: auto;
}

.steps-pane {
  display: flex;
  flex-direction: column;
  gap: 12px;
  width: 100%;
  flex: 1;
  min-height: 0;
}

.steps-pane :deep(.pipeline-panel) {
  flex: 0 0 auto;
}

.inspector-section {
  margin-bottom: 12px;
}

.section-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  font-weight: 600;
  margin-bottom: 6px;
}

.io-row {
  display: flex;
  gap: 8px;
  align-items: flex-start;
  margin-bottom: 6px;
}

.io-row .v-text-field {
  flex: 1;
}

.output-row {
  flex-direction: column;
}

.output-row .v-text-field {
  width: 100%;
}

.output-row .v-btn {
  align-self: flex-end;
}

.inspector-label {
  font-size: 0.75rem;
  color: rgba(0, 0, 0, 0.6);
  margin-bottom: 2px;
}

.inspector-type {
  font-weight: 600;
  color: #2d2d2d;
}

.params-preview {
  background: rgba(0, 0, 0, 0.04);
  border-radius: 6px;
  padding: 8px;
  font-size: 0.75rem;
  line-height: 1.3;
  max-height: 200px;
  overflow: auto;
}

.preview-card {
  flex: 1;
  width: 100%;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.editor-preview-panel {
  display: flex;
  flex-direction: column;
  gap: 12px;
  flex: 1;
  width: 100%;
}

.editor-preview-panel > * {
  width: 100%;
}

.preview-quick-steps {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.quick-step-chips {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.preview-controls {
  display: flex;
  flex-wrap: wrap;
  gap: 12px;
  align-items: flex-start;
}

.preview-mode-buttons {
  display: flex;
  gap: 4px;
}

.preview-summary {
  font-size: 0.85rem;
  color: rgba(0, 0, 0, 0.65);
  display: flex;
  justify-content: space-between;
  gap: 8px;
  flex-wrap: wrap;
}

.preview-body {
  flex: 1;
  display: flex;
  flex-direction: column;
  min-height: 0;
}

.preview-output-block {
  flex: 1;
  min-height: 200px;
  overflow: auto;
}

.diff-output-block {
  flex: 1;
  min-height: 200px;
  padding: 12px;
  border-radius: 8px;
  background: rgba(0, 0, 0, 0.04);
  font-family: 'JetBrains Mono', 'Fira Code', monospace;
  overflow: auto;
}

.preview-text-row {
  flex: 1;
}

.preview-text-panel {
  flex: 1;
  display: flex;
  flex-direction: column;
}

.preview-text-header {
  font-size: 0.85rem;
  font-weight: 600;
  margin-bottom: 4px;
  color: rgba(0, 0, 0, 0.65);
}

.diff-line {
  font-family: 'JetBrains Mono', 'Fira Code', monospace;
  font-size: 0.85rem;
  padding: 2px 4px;
  border-left: 3px solid transparent;
  white-space: pre-wrap;
}

.diff-line.diff-add {
  background: rgba(76, 175, 80, 0.15);
  border-color: rgba(76, 175, 80, 0.5);
}

.diff-line.diff-remove {
  background: rgba(244, 67, 54, 0.15);
  border-color: rgba(244, 67, 54, 0.5);
  text-decoration: line-through;
}

.diff-line.diff-equal {
  color: rgba(0, 0, 0, 0.75);
}

.history-panel-wrapper {
  border: 1px solid rgba(20, 20, 20, 0.08);
  width: 100%;
  flex: 1;
  display: flex;
  flex-direction: column;
}

.yaml-preview {
  max-height: 180px;
  overflow: auto;
  background: rgba(0, 0, 0, 0.05);
  padding: 8px;
  border-radius: 4px;
  white-space: pre-wrap;
  font-size: 0.8rem;
}

.delete-dialog-note {
  font-size: 0.8rem;
  color: rgba(33, 33, 33, 0.7);
  margin-top: 6px;
}

.close-dialog-note {
  font-size: 0.85rem;
  color: rgba(33, 33, 33, 0.75);
  margin-top: 6px;
}

.status-bar-wrapper {
  flex: 0 0 auto;
  min-height: 44px;
  display: flex;
  align-items: center;
}

@media (max-width: 960px) {
  .workspace-toolbar {
    flex-direction: column;
    align-items: flex-start;
    gap: 12px;
  }

  .toolbar-actions {
    width: 100%;
    justify-content: flex-start;
  }

  .toolbar-divider {
    display: none;
  }
}
</style>
