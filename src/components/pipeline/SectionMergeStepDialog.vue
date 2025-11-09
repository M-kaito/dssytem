<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { open } from '@tauri-apps/plugin-dialog'
import { useAppStore } from '@/stores/app'
import { SectionMergerAPI } from '@/api/section-merger'
import type { PipelineStep } from '@/types/pipeline'
import type {
  SectionMergeInputFile,
  SectionMergeStepParams,
  SectionMergeExportMode,
} from '@/types/section-merger'

const appStore = useAppStore()

type SectionMergeProjectEntryOption = {
  value: string
  title: string
  kind: 'file' | 'dir'
}

const props = defineProps<{
  modelValue: boolean
  projectEntries?: SectionMergeProjectEntryOption[]
  projectRoot?: string
}>()

const emit = defineEmits<{
  (e: 'update:modelValue', value: boolean): void
  (e: 'submit', step: Omit<PipelineStep, 'id'>): void
  (e: 'cancel'): void
}>()

type InputRow = SectionMergeInputFile & { id: string }

const stepName = ref('section_merge_v1')
const inputRows = ref<InputRow[]>([])
const startTag = ref('#本文\\np\\.([0-9]{3})')
const endTag = ref('</section>')
const regexMode = ref(true)
const keyPrefix = ref('p')
const fillMissing = ref(true)
const outputMode = ref<'per_section' | 'single_file'>('per_section')
const singleTemplate = ref<'stacked' | 'raw'>('stacked')
const exportMode = ref<SectionMergeExportMode>('none')
const exportDirectory = ref('')
const perSectionPattern = ref('p{key}.txt')
const exportSinglePath = ref('')
const detectionCounts = ref<Array<{ name: string; count: number }>>([])
const detectingCounts = ref(false)
const detectionError = ref<string | null>(null)

const hasInputs = computed(() => inputRows.value.some((row) => row.path.trim().length > 0))
const projectFileItems = computed(() => props.projectEntries ?? [])
const canDetect = computed(
  () => hasInputs.value && startTag.value.trim().length > 0 && endTag.value.trim().length > 0
)
function closeDialog() {
  emit('update:modelValue', false)
  emit('cancel')
}

function addInputRow() {
  inputRows.value.push({
    id: `src-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`,
    label: '',
    path: '',
  })
  clearDetection()
}

function removeInputRow(rowId: string) {
  inputRows.value = inputRows.value.filter((row) => row.id !== rowId)
  clearDetection()
}

function clearDetection() {
  detectionCounts.value = []
  detectionError.value = null
  detectingCounts.value = false
}

function resetForm() {
  stepName.value = 'section_merge_v1'
  inputRows.value = []
  addInputRow()
  startTag.value = '#本文\\np\\.([0-9]{3})'
  endTag.value = '</section>'
  regexMode.value = true
  keyPrefix.value = 'p'
  fillMissing.value = true
  outputMode.value = 'per_section'
  singleTemplate.value = 'stacked'
  exportMode.value = 'none'
  exportDirectory.value = ''
  perSectionPattern.value = 'p{key}.txt'
  exportSinglePath.value = ''
  clearDetection()
}

resetForm()

watch(
  () => props.modelValue,
  (open) => {
    if (open) {
      resetForm()
    }
  }
)

watch([startTag, endTag, regexMode, keyPrefix, fillMissing], () => clearDetection())
watch(
  () => inputRows.value.map((row) => `${row.path}|${row.label}`).join(';'),
  () => clearDetection()
)

function resolveAbsolutePath(path: string) {
  if (!path) return path
  if (/^([a-zA-Z]:\\|\\\\|\/)/.test(path)) {
    return path
  }
  if (!props.projectRoot) {
    return path
  }
  const normalizedRoot = props.projectRoot.replace(/[/\\]+$/, '')
  const trimmed = path.replace(/^[/\\]+/, '')
  return `${normalizedRoot}/${trimmed}`.replace(/\\/g, '/')
}

function buildDetectionRequest() {
  const files = inputRows.value
    .filter((row) => row.path.trim())
    .map((row, index) => ({
      source_name: row.label.trim() || `source_${index + 1}`,
      path: resolveAbsolutePath(row.path.trim()),
    }))

  if (!files.length) {
    throw new Error('入力ファイルを設定してください')
  }

  return {
    sources: files,
    extractor: {
      start_tag: startTag.value,
      end_tag: endTag.value,
      regex_mode: regexMode.value,
    },
    options: {
      fill_missing: fillMissing.value,
      key_prefix: keyPrefix.value.trim() || undefined,
    },
  }
}

async function detectSections() {
  if (!canDetect.value) return
  detectingCounts.value = true
  detectionError.value = null
  detectionCounts.value = []
  try {
    const request = buildDetectionRequest()
    const response = await SectionMergerAPI.merge(request)
    if (!response.success) {
      detectionError.value = response.error
      appStore.addNotification({
        type: 'error',
        message: `タグ検出に失敗しました: ${response.error}`,
        duration: 4000,
      })
      return
    }
    const result = response.data
    detectionCounts.value =
      result.source_counts?.map((entry) => ({
        name: entry.source_name,
        count: entry.sections_found,
      })) ?? []
    if (!detectionCounts.value.length) {
      detectionError.value = 'タグが見つかりませんでした'
    }
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error)
    detectionError.value = message
    appStore.addNotification({
      type: 'error',
      message: `タグ検出に失敗しました: ${message}`,
      duration: 4000,
    })
  } finally {
    detectingCounts.value = false
  }
}

async function browseFile(row: InputRow) {
  try {
    const selected = await open({
      multiple: false,
      title: '入力ファイルを選択',
    })
    if (typeof selected === 'string') {
      row.path = selected
      if (!row.label.trim()) {
        row.label = selected.split(/[/\\]/).pop() ?? 'source'
      }
    }
  } catch (error) {
    console.error('file select failed', error)
  }
}

async function browseDirectory() {
  try {
    const selected = await open({
      directory: true,
      multiple: false,
      title: '出力ディレクトリを選択',
      defaultPath: exportDirectory.value || props.projectRoot,
    })
    if (typeof selected === 'string') {
      exportDirectory.value = selected
    }
  } catch (error) {
    console.error('dir select failed', error)
  }
}

async function browseSinglePath() {
  try {
    const selected = await open({
      multiple: false,
      title: '単一ファイルの保存先を選択',
      defaultPath: exportSinglePath.value || props.projectRoot,
    })
    if (typeof selected === 'string') {
      exportSinglePath.value = selected
    }
  } catch (error) {
    console.error('file select failed', error)
  }
}

const canSubmit = computed(() => {
  if (!stepName.value.trim()) return false
  if (!hasInputs.value) return false
  if (!startTag.value.trim() || !endTag.value.trim()) return false
  if (exportMode.value === 'per_section' && !exportDirectory.value.trim()) return false
  if (exportMode.value === 'single_file' && !exportSinglePath.value.trim()) return false
  return true
})

function buildParams(): SectionMergeStepParams {
  const files = inputRows.value
    .filter((row) => row.path.trim())
    .map<SectionMergeInputFile>((row) => ({
      label: row.label.trim() || row.path.split(/[/\\]/).pop() || 'source',
      path: row.path.trim(),
    }))

  const params: SectionMergeStepParams = {
    input_files: files,
    start_tag: startTag.value,
    end_tag: endTag.value,
    regex_mode: regexMode.value,
    key_prefix: keyPrefix.value.trim() || undefined,
    fill_missing: fillMissing.value,
    output_mode: outputMode.value,
    single_file_template: singleTemplate.value,
  }

  if (exportMode.value !== 'none') {
    params.export = {
      mode: exportMode.value,
      directory: exportDirectory.value.trim() || undefined,
      file_pattern: perSectionPattern.value.trim() || undefined,
      single_file_path: exportSinglePath.value.trim() || undefined,
    }
  }

  return params
}

function handleSubmit() {
  if (!canSubmit.value) return
  const inputs = inputRows.value.filter((row) => row.path.trim())
  if (!inputs.length) return

  const params = buildParams()
  const step: Omit<PipelineStep, 'id'> = {
    name: stepName.value.trim(),
    type: 'section_merge',
    enabled: true,
    params: params as unknown as Record<string, unknown>,
  }
  emit('submit', step)
  emit('update:modelValue', false)
}
</script>

<template>
  <v-dialog
    :model-value="modelValue"
    max-width="900"
    scrollable
    @update:model-value="(value) => emit('update:modelValue', value)"
  >
    <v-card>
      <v-card-title class="d-flex align-center justify-space-between">
        <div>
          <div class="text-h6">SectionMerger ステップの設定</div>
          <div class="text-caption text-medium-emphasis">
            入力ファイルとタグを指定してページ単位で統合します
          </div>
        </div>
        <v-btn icon="mdi-close" variant="text" @click="closeDialog" />
      </v-card-title>

      <v-card-text class="d-flex flex-column gap-4">
        <v-text-field
          v-model="stepName"
          label="ステップ名"
          density="comfortable"
          variant="outlined"
          hide-details
        />

        <div class="section-block">
          <div class="section-title">入力ファイル</div>
          <div class="text-caption mb-2">
            ページ単位で揃っているファイルを順番に追加してください
          </div>

          <v-card
            v-for="row in inputRows"
            :key="row.id"
            class="pa-3 mb-2"
            variant="tonal"
          >
            <div class="d-flex gap-3 flex-wrap">
              <v-text-field
                v-model="row.label"
                label="ソース名"
                density="comfortable"
                variant="outlined"
                class="flex-1"
              />
              <v-autocomplete
                v-model="row.path"
                :items="projectFileItems"
                label="プロジェクト内ファイル"
                density="comfortable"
                variant="outlined"
                hide-details
                class="flex-1"
                item-title="title"
                item-value="value"
                clearable
              />
            </div>
            <div class="d-flex gap-2 mt-2 flex-wrap">
              <v-text-field
                v-model="row.path"
                label="ファイルパス"
                density="comfortable"
                variant="outlined"
                class="flex-1"
              />
              <v-btn
                variant="text"
                prepend-icon="mdi-folder"
                @click="browseFile(row)"
              >
                参照
              </v-btn>
              <v-btn icon="mdi-delete" variant="text" color="error" @click="removeInputRow(row.id)" />
            </div>
          </v-card>

        <v-btn
          variant="tonal"
          size="small"
          prepend-icon="mdi-plus"
          @click="addInputRow"
        >
          ソースを追加
        </v-btn>

        <div class="d-flex flex-wrap gap-3 align-center mt-4">
          <v-btn
            variant="outlined"
            size="small"
            prepend-icon="mdi-eye"
            :disabled="!canDetect || detectingCounts"
            :loading="detectingCounts"
            @click="detectSections"
          >
            タグ検出を確認
          </v-btn>
          <div v-if="detectionCounts.length" class="d-flex flex-wrap gap-2">
            <v-chip
              v-for="item in detectionCounts"
              :key="item.name"
              size="small"
              variant="tonal"
            >
              {{ item.name }}: {{ item.count }}件
            </v-chip>
          </div>
          <div v-else-if="detectionError" class="text-danger text-caption">
            {{ detectionError }}
          </div>
        </div>
      </div>

        <div class="section-block">
          <div class="section-title">タグ設定</div>
          <div class="d-flex flex-column flex-md-row gap-3">
            <v-text-field
              v-model="startTag"
              label="開始タグ / 正規表現"
              density="comfortable"
              variant="outlined"
            />
            <v-text-field
              v-model="endTag"
              label="終了タグ / 正規表現"
              density="comfortable"
              variant="outlined"
            />
          </div>
          <div class="d-flex flex-wrap gap-3">
            <v-switch
              v-model="regexMode"
              label="正規表現モード"
              inset
              hide-details
            />
            <v-switch
              v-model="fillMissing"
              label="欠損ページを空で埋める"
              inset
              hide-details
            />
            <v-text-field
              v-model="keyPrefix"
              label="キー接頭辞(例: p)"
              density="comfortable"
              variant="outlined"
              hide-details
              style="max-width: 200px"
            />
          </div>
        </div>

        <div class="section-block">
          <div class="section-title">出力モード</div>
          <v-radio-group v-model="outputMode" inline hide-details>
            <v-radio label="ページごとのファイル" value="per_section" />
            <v-radio label="1つのファイルに統合" value="single_file" />
          </v-radio-group>

          <div v-if="outputMode === 'single_file'" class="mt-2">
            <v-select
              v-model="singleTemplate"
              :items="[
                { value: 'stacked', title: '#キーごとにブロック化' },
                { value: 'raw', title: 'シンプルに連結' },
              ]"
              label="テンプレート"
              density="comfortable"
              variant="outlined"
            />
          </div>
        </div>

        <div class="section-block">
          <div class="section-title">エクスポート設定</div>
          <v-radio-group v-model="exportMode" hide-details>
            <v-radio label="エクスポートしない" value="none" />
            <v-radio label="ページごとに書き出す" value="per_section" />
            <v-radio label="単一ファイルに書き出す" value="single_file" />
          </v-radio-group>

          <div v-if="exportMode === 'per_section'" class="mt-2 d-flex flex-column gap-2">
            <v-text-field
              v-model="exportDirectory"
              label="出力ディレクトリ"
              density="comfortable"
              variant="outlined"
            />
            <v-btn variant="text" prepend-icon="mdi-folder" @click="browseDirectory">
              ディレクトリを選択
            </v-btn>
            <v-text-field
              v-model="perSectionPattern"
              label="ファイル名パターン（{key}, {index}利用可）"
              density="comfortable"
              variant="outlined"
            />
          </div>

          <div v-else-if="exportMode === 'single_file'" class="mt-2 d-flex flex-column gap-2">
            <v-text-field
              v-model="exportSinglePath"
              label="保存先ファイルパス"
              density="comfortable"
              variant="outlined"
            />
            <v-btn variant="text" prepend-icon="mdi-folder" @click="browseSinglePath">
              ファイルを選択
            </v-btn>
          </div>
        </div>
      </v-card-text>

      <v-divider />

      <v-card-actions class="justify-end gap-3">
        <v-btn variant="text" @click="closeDialog">キャンセル</v-btn>
        <v-btn color="primary" :disabled="!canSubmit" @click="handleSubmit">
          ステップに追加
        </v-btn>
      </v-card-actions>
    </v-card>
  </v-dialog>
</template>

<style scoped>
.section-block {
  border: 1px solid rgba(0, 0, 0, 0.08);
  border-radius: 12px;
  padding: 16px;
}

.section-title {
  font-weight: 600;
  margin-bottom: 8px;
}
</style>
