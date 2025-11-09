<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import type { PipelineStepTemplate } from '@/constants/pipelineStepTemplates'
import type {
  PipelineInputMode,
  PipelineStep,
  PipelineArtifact,
} from '@/types/pipeline'
import { useAppStore } from '@/stores/app'
import SectionMergeStepDialog from './SectionMergeStepDialog.vue'

type ArtifactOption = {
  id: string
  label: string
  originStepId?: string
}

type ProjectEntryOption = {
  path: string
  relativePath: string
  label: string
  kind: 'file' | 'dir'
}

type ImportExternalHandler = (payload: { kind: 'file' | 'dir'; destination?: string }) => Promise<string[]>

interface OutputSlotForm {
  slot: string
  label: string
  pattern: string
  description: string
}

const props = defineProps<{
  modelValue: boolean
  templates: PipelineStepTemplate[]
  enableCustomEntry?: boolean
  availableArtifacts?: ArtifactOption[]
  projectRoot?: string
  projectEntries?: ProjectEntryOption[]
  importExternal?: ImportExternalHandler
}>()

const emit = defineEmits<{
  (e: 'update:modelValue', value: boolean): void
  (e: 'create-step', step: Omit<PipelineStep, 'id'>): void
  (e: 'close'): void
  (e: 'request-custom'): void
}>()

const appStore = useAppStore()
const searchQuery = ref('')
const selectedCategory = ref<string>('all')
const selectedTemplate = ref<PipelineStepTemplate | null>(null)
const stepName = ref('')
const tags = ref<string[]>([])
const inputMode = ref<PipelineInputMode>('artifact')
const inputArtifactId = ref<string | null>(null)
const inputPath = ref('')
const outputRows = ref<OutputSlotForm[]>([])
const selectedProjectEntry = ref<string | null>(null)
const importDestination = ref(generateImportFolderName())
const importing = ref(false)
const showSectionMergeDialog = ref(false)

const artifactOptions = computed(() => props.availableArtifacts ?? [])
const hasArtifacts = computed(() => artifactOptions.value.length > 0)
const projectEntryItems = computed(() =>
  (props.projectEntries ?? []).map((entry) => ({
    value: entry.relativePath || '.',
    title: entry.label,
    kind: entry.kind,
  }))
)
const hasProjectContext = computed(() => Boolean(props.projectRoot))

const categories = computed(() => {
  const unique = new Set<string>()
  props.templates.forEach((template) => {
    unique.add(template.category)
  })
  return ['all', ...unique]
})

const filteredTemplates = computed(() => {
  const query = searchQuery.value.trim().toLowerCase()
  return props.templates.filter((template) => {
    const matchCategory = selectedCategory.value === 'all' || template.category === selectedCategory.value
    if (!matchCategory) return false
    if (!query) return true
    const haystack = [template.label, template.description, ...template.keywords].join(' ').toLowerCase()
    return haystack.includes(query)
  })
})

const artifactPreview = computed(() => {
  if (!selectedTemplate.value || !stepName.value.trim()) return []
  return outputRows.value.map((row, index) => {
    const slot = row.slot.trim() || `slot_${index + 1}`
    return {
      id: `${slugify(stepName.value)}.${slugify(slot)}`,
      slot,
    }
  })
})

const showDefaultForm = computed(() => {
  if (!selectedTemplate.value) return false
  return selectedTemplate.value.customForm !== 'section_merge'
})

function defaultInputMode(): PipelineInputMode {
  if (hasArtifacts.value) return 'artifact'
  if (hasProjectContext.value) return 'project'
  return 'external'
}

const validationMessages = computed(() => {
  if (!selectedTemplate.value) return []
  const errors: string[] = []
  const trimmedName = stepName.value.trim()
  if (!trimmedName) {
    errors.push('工程名を入力してください')
  }

  if (!outputRows.value.length) {
    errors.push('少なくとも1つの出力を定義してください')
  }

  const slotNames = new Set<string>()
  outputRows.value.forEach((row, index) => {
    const label = `出力 #${index + 1}`
    const slot = row.slot.trim()
    if (!slot) {
      errors.push(`${label}: スロット名を入力してください`)
    } else if (slotNames.has(slot)) {
      errors.push(`${label}: スロット名が重複しています`)
    } else {
      slotNames.add(slot)
    }

    if (!row.pattern.trim()) {
      errors.push(`${label}: ファイル名テンプレートを入力してください`)
    }
  })

  if (inputMode.value === 'artifact') {
    if (!artifactOptions.value.length) {
      errors.push('参照可能な前工程の成果物がありません')
    } else if (!inputArtifactId.value) {
      errors.push('参照する成果物を選択してください')
    }
  } else if (inputMode.value === 'project') {
    if (!inputPath.value.trim()) {
      errors.push('プロジェクト内のファイルまたはフォルダを選択してください')
    }
  } else if (inputMode.value === 'external') {
    if (!inputPath.value.trim()) {
      errors.push('外部から取り込むファイルを追加してください（取り込みボタンを使用）')
    }
  }

  return errors
})

const canSubmit = computed(() => validationMessages.value.length === 0 && Boolean(selectedTemplate.value))

watch(
  () => props.modelValue,
  (open) => {
    if (open) {
      searchQuery.value = ''
      selectedCategory.value = 'all'
    } else {
      resetSelection()
    }
  }
)

watch(artifactOptions, (options) => {
  if (!options.length) {
    inputArtifactId.value = null
    if (inputMode.value === 'artifact') {
      inputMode.value = hasProjectContext.value ? 'project' : 'external'
    }
    return
  }
  if (!inputArtifactId.value) {
    inputArtifactId.value = options[0].id
  }
})

watch(selectedProjectEntry, (value) => {
  if (inputMode.value !== 'project') return
  if (!value) return
  if (inputPath.value !== value) {
    inputPath.value = value
  }
})

watch(
  () => inputPath.value,
  (value) => {
    if (inputMode.value !== 'project') return
    const target = value?.trim() ?? ''
    if (!target) {
      if (selectedProjectEntry.value) {
        selectedProjectEntry.value = null
      }
      return
    }
    if (selectedProjectEntry.value === target) return
    const exists = projectEntryItems.value.some((item) => item.value === target)
    selectedProjectEntry.value = exists ? target : null
  }
)

watch(
  () => hasArtifacts.value,
  (available) => {
    if (!available && inputMode.value === 'artifact') {
      inputMode.value = hasProjectContext.value ? 'project' : 'external'
    }
  }
)

watch(
  () => inputMode.value,
  (mode, previous) => {
    if (mode !== 'project' && previous === 'project') {
      selectedProjectEntry.value = null
      if (mode === 'external') {
        inputPath.value = ''
      }
    }
    if (mode === 'external' && !importDestination.value.trim()) {
      importDestination.value = generateImportFolderName()
    }
    if (mode === 'project' && !inputPath.value && selectedProjectEntry.value) {
      inputPath.value = selectedProjectEntry.value
    }
  }
)

function closeDialog() {
  emit('update:modelValue', false)
  emit('close')
  resetSelection()
}

function resetSelection() {
  selectedTemplate.value = null
  stepName.value = ''
  tags.value = []
  inputMode.value = defaultInputMode()
  inputArtifactId.value = hasArtifacts.value ? artifactOptions.value[0]?.id ?? null : null
  inputPath.value = ''
  outputRows.value = []
  selectedProjectEntry.value = null
  importDestination.value = generateImportFolderName()
  importing.value = false
}

function clearSelection() {
  resetSelection()
}

function handleSelect(template: PipelineStepTemplate) {
  selectedTemplate.value = template
  if (template.customForm === 'section_merge') {
    showSectionMergeDialog.value = true
  } else {
    initializeForm(template)
  }
}

function initializeForm(template: PipelineStepTemplate) {
  stepName.value = generateDefaultStepName(template)
  tags.value = []
  inputMode.value = defaultInputMode()
  inputArtifactId.value = hasArtifacts.value ? artifactOptions.value[0]?.id ?? null : null
  inputPath.value = ''
  outputRows.value = [createOutputSlot(template, 1)]
  selectedProjectEntry.value = null
  importDestination.value = generateImportFolderName()
}

function generateDefaultStepName(template: PipelineStepTemplate) {
  const safe = template.type.replace(/[^a-z0-9]+/gi, '_')
  const normalized = safe.replace(/^_+|_+$/g, '')
  return `${normalized || 'step'}_v1`
}

function createOutputSlot(template: PipelineStepTemplate, index: number): OutputSlotForm {
  const slot = index === 1 ? 'fragments' : `slot_${index}`
  const base = slugify(stepName.value || template.type)
  return {
    slot,
    label: `${template.label} #${index}`,
    pattern: `${base}_{index:03}.txt`,
    description: '',
  }
}

function addOutputRow() {
  if (!selectedTemplate.value) return
  const nextIndex = outputRows.value.length + 1
  outputRows.value = [...outputRows.value, createOutputSlot(selectedTemplate.value, nextIndex)]
}

function removeOutputRow(index: number) {
  outputRows.value = outputRows.value.filter((_, idx) => idx !== index)
}

function slugify(value: string) {
  const normalized = value
    .trim()
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '_')
    .replace(/^_+|_+$/g, '')
  return normalized || 'step'
}

function cloneParams(defaults: Record<string, unknown> = {}) {
  return JSON.parse(JSON.stringify(defaults))
}

function buildOutputs(): PipelineArtifact[] {
  return outputRows.value.map((row, index) => {
    const slot = row.slot.trim() || `slot_${index + 1}`
    return {
      id: `${slugify(stepName.value)}.${slugify(slot)}`,
      slot,
      label: row.label.trim() || slot,
      pattern: row.pattern.trim() || undefined,
      description: row.description.trim() || undefined,
    }
  })
}

function generateImportFolderName() {
  const now = new Date()
  const stamp = now
    .toISOString()
    .replace(/[-:]/g, '')
    .replace('T', '_')
    .split('.')[0]
  return `external_${stamp}`
}

async function handleImport(kind: 'file' | 'dir') {
  if (!props.importExternal) {
    appStore.addNotification({
      type: 'warning',
      message: '取り込み機能は現在利用できません',
      duration: 3000,
    })
    return
  }
  if (!props.projectRoot) {
    appStore.addNotification({
      type: 'warning',
      message: 'プロジェクトを先に選択してください',
      duration: 3000,
    })
    return
  }
  importing.value = true
  try {
    let destination = importDestination.value.trim()
    if (!destination) {
      const autoName = generateImportFolderName()
      importDestination.value = autoName
      destination = autoName
    }
    const result = await props.importExternal({
      kind,
      destination: destination || undefined,
    })
    if (result && result.length) {
      inputPath.value = result[0]
      if (inputMode.value === 'project') {
        selectedProjectEntry.value = result[0]
      }
    }
  } catch (error) {
    appStore.addNotification({
      type: 'error',
      message: `取り込みに失敗しました: ${error}`,
      duration: 4000,
    })
  } finally {
    importing.value = false
  }
}

function handleSubmit() {
  if (!selectedTemplate.value || !canSubmit.value) return
  const params = cloneParams(selectedTemplate.value.defaultParams)
  const outputs = buildOutputs()
  const trimmedName = stepName.value.trim()
  const trimmedPath = inputPath.value.trim()

  let stepInputs: string[] | undefined
  let inputMeta =
    inputMode.value === 'artifact'
      ? {
          mode: 'artifact' as PipelineInputMode,
          sourceId: inputArtifactId.value ?? undefined,
        }
      : {
          mode: inputMode.value,
          path: trimmedPath || undefined,
        }

  if (inputMode.value === 'artifact' && inputArtifactId.value) {
    stepInputs = [inputArtifactId.value]
  }

  const step: Omit<PipelineStep, 'id'> = {
    name: trimmedName,
    type: selectedTemplate.value.type,
    enabled: true,
    params,
    tags: tags.value.length ? [...tags.value] : undefined,
    inputs: stepInputs,
    outputs,
    meta: {
      input: inputMeta,
    },
  }
  emit('create-step', step)
}

function handleSectionMergeSubmit(step: Omit<PipelineStep, 'id'>) {
  emit('create-step', step)
  showSectionMergeDialog.value = false
  closeDialog()
}

function handleSectionMergeCancel() {
  showSectionMergeDialog.value = false
  selectedTemplate.value = null
}
</script>

<template>
  <v-dialog
    :model-value="modelValue"
    max-width="960"
    scrollable
    @update:model-value="(val) => emit('update:modelValue', val)"
    @keydown.esc="closeDialog"
  >
    <v-card class="step-library-card">
      <v-card-title class="d-flex justify-space-between align-center">
        <div>
          <div class="text-h5">ステップライブラリ</div>
          <div class="text-caption text-medium-emphasis">
            追加したいステップを選んでください。検索やカテゴリで絞り込めます。
          </div>
        </div>
        <v-btn icon="mdi-close" variant="text" @click="closeDialog" />
      </v-card-title>

      <v-card-text>
        <div class="d-flex flex-column flex-md-row gap-3 mb-4">
          <v-text-field
            v-model="searchQuery"
            label="ステップ名・説明・キーワードで検索"
            variant="outlined"
            prepend-inner-icon="mdi-magnify"
            hide-details
            density="comfortable"
          />
          <v-chip-group
            v-model="selectedCategory"
            column
            class="category-chips"
          >
            <v-chip
              v-for="category in categories"
              :key="category"
              :value="category"
              variant="outlined"
              filter
            >
              {{ category === 'all' ? 'すべて' : category }}
            </v-chip>
          </v-chip-group>
        </div>

        <v-row dense>
          <v-col
            v-for="template in filteredTemplates"
            :key="template.type"
            cols="12"
            md="6"
          >
            <v-card
              :class="['step-card', { 'step-card--active': selectedTemplate?.type === template.type }]"
              :elevation="selectedTemplate?.type === template.type ? 3 : 1"
            >
              <div class="d-flex align-start gap-3">
                <v-avatar color="primary" size="44">
                  <v-icon size="26">{{ template.icon }}</v-icon>
                </v-avatar>
                <div class="flex-1">
                  <div class="d-flex align-center justify-space-between">
                    <div>
                      <div class="text-subtitle-1 font-weight-medium">
                        {{ template.label }}
                      </div>
                      <div class="text-caption text-medium-emphasis">{{ template.category }}</div>
                    </div>
                    <v-btn
                      color="primary"
                      size="small"
                      variant="tonal"
                      prepend-icon="mdi-plus"
                      @click.stop="handleSelect(template)"
                    >
                      {{ selectedTemplate?.type === template.type ? '再設定' : '設定' }}
                    </v-btn>
                  </div>
                  <p class="text-body-2 mt-2 mb-0">
                    {{ template.description }}
                  </p>
                  <div class="mt-2 step-keywords">
                    <v-chip
                      v-for="keyword in template.keywords"
                      :key="keyword"
                      size="x-small"
                      variant="outlined"
                      class="mr-1 mb-1"
                    >
                      {{ keyword }}
                    </v-chip>
                  </div>
                </div>
              </div>
            </v-card>
          </v-col>
        </v-row>

        <v-alert
          v-if="!filteredTemplates.length"
          type="info"
          class="mt-4"
        >
          条件に一致するステップがありません。検索条件を変えてください。
        </v-alert>

        <v-expand-transition>
          <v-card
            v-if="showDefaultForm"
            class="step-config-card mt-4"
            variant="outlined"
          >
            <v-card-title class="d-flex align-center gap-3 flex-wrap">
              <div class="d-flex align-center gap-3">
                <v-avatar color="primary" size="44">
                  <v-icon size="26">{{ selectedTemplate?.icon ?? 'mdi-cube' }}</v-icon>
                </v-avatar>
                <div>
                  <div class="text-subtitle-1 font-weight-medium">
                    {{ selectedTemplate?.label ?? '' }}
                  </div>
                  <div class="text-caption text-medium-emphasis">
                    {{ selectedTemplate?.description ?? '' }}
                  </div>
                </div>
              </div>
              <v-spacer />
              <v-btn icon="mdi-close" variant="text" @click="clearSelection" />
            </v-card-title>

            <v-divider />

            <v-card-text>
              <v-form class="step-config-form" @submit.prevent="handleSubmit">
                <v-row dense>
                  <v-col cols="12" md="6">
                    <v-text-field
                      v-model="stepName"
                      label="工程名"
                      hint="例: Split_Chapter_V1"
                      persistent-hint
                      required
                    />
                  </v-col>
                  <v-col cols="12" md="6">
                    <v-combobox
                      v-model="tags"
                      label="ラベル (任意)"
                      multiple
                      chips
                      clearable
                      hide-details
                      density="comfortable"
                      hint="検索やフィルタ用のタグを設定できます"
                      persistent-hint
                    />
                  </v-col>
                </v-row>

                <v-divider class="my-4" />

                <div class="section-title">入力ソース</div>
                <v-radio-group
                  v-model="inputMode"
                  class="input-mode-group"
                  inline
                >
                  <v-radio
                    label="前工程の成果物を使用"
                    value="artifact"
                    :disabled="!artifactOptions.length"
                  />
                  <v-radio
                    value="project"
                    label="プロジェクト内のファイル / フォルダ"
                    :disabled="!hasProjectContext"
                  />
                  <v-radio value="external" class="filesystem-radio" :disabled="!hasProjectContext">
                    <template #label>
                      <div class="filesystem-radio-label">
                        <div>ファイル/フォルダから読み込む</div>
                        <div
                          v-if="inputMode === 'external' && hasProjectContext"
                          class="import-inline"
                        >
                          <div class="import-destination-field">
                            <v-text-field
                              v-model="importDestination"
                              label="取り込みフォルダ名"
                              density="compact"
                              variant="outlined"
                              hide-details
                              class="import-destination"
                              hint="input/{フォルダ名} に作成されます"
                              persistent-hint
                              @click.stop
                            />
                            <div class="text-caption">
                              実際の保存先: <code>input/{{ importDestination || '(自動生成)' }}</code>
                            </div>
                          </div>
                          <v-btn
                            color="secondary"
                            variant="tonal"
                            size="small"
                            :loading="importing"
                            prepend-icon="mdi-file-import"
                            class="import-btn"
                            @click.stop="handleImport('file')"
                          >
                            ファイル取り込み
                          </v-btn>
                          <v-btn
                            color="secondary"
                            variant="text"
                            size="small"
                            :loading="importing"
                            prepend-icon="mdi-folder-upload"
                            class="import-btn"
                            @click.stop="handleImport('dir')"
                          >
                            フォルダ取り込み
                          </v-btn>
                        </div>
                      </div>
                    </template>
                  </v-radio>
                </v-radio-group>

                <v-row dense v-if="inputMode === 'artifact'">
                  <v-col cols="12" md="6">
                    <v-select
                      v-model="inputArtifactId"
                      :items="artifactOptions"
                      item-title="label"
                      item-value="id"
                      label="参照する成果物"
                      hint="前工程で命名した出力を選択"
                      persistent-hint
                    />
                  </v-col>
                </v-row>

                <v-row dense v-else-if="inputMode === 'project'">
                  <v-col cols="12" v-if="projectEntryItems.length">
                    <v-autocomplete
                      v-model="selectedProjectEntry"
                      :items="projectEntryItems"
                      item-title="title"
                      item-value="value"
                      label="プロジェクト内のファイル / フォルダ"
                      prepend-inner-icon="mdi-folder"
                      persistent-hint
                      hint="プロジェクトに存在するファイルやフォルダから選択できます"
                      clearable
                    />
                  </v-col>
                  <v-col cols="12">
                    <v-text-field
                      v-model="inputPath"
                      label="入力パス / パターン"
                      hint="例: input/articles/*.txt"
                      persistent-hint
                    />
                  </v-col>
                </v-row>

                <v-row dense v-else>
                  <v-col cols="12">
                    <v-text-field
                      v-model="inputPath"
                      label="取り込んだファイル / フォルダ"
                      hint="取り込みが完了すると自動的に設定されます"
                      persistent-hint
                      readonly
                    />
                  </v-col>
                  <v-col cols="12">
                    <v-alert type="info" variant="tonal">
                      外部ソースを取り込むと、プロジェクトの <code>input/{{ importDestination || '(auto)' }}</code> 内にコピーされます。
                    </v-alert>
                  </v-col>
                </v-row>


                <v-divider class="my-4" />

                <div class="section-title">出力定義</div>
                <div class="output-rows">
                  <div
                    v-for="(row, index) in outputRows"
                    :key="`output-row-${index}`"
                    class="output-row"
                  >
                    <v-row dense>
                      <v-col cols="12" md="3">
                        <v-text-field
                          v-model="row.slot"
                          label="スロット名"
                          hint="後工程から参照するID"
                          persistent-hint
                        />
                      </v-col>
                      <v-col cols="12" md="4">
                        <v-text-field
                          v-model="row.pattern"
                          label="ファイル名テンプレート"
                          hint="例: chapter_{index:03}.txt"
                          persistent-hint
                        />
                      </v-col>
                      <v-col cols="12" md="4">
                        <v-text-field
                          v-model="row.label"
                          label="表示用ラベル"
                          hint="UIに表示する任意の名称"
                          persistent-hint
                        />
                      </v-col>
                      <v-col cols="12" md="1" class="d-flex align-center justify-end">
                        <v-btn
                          icon="mdi-close"
                          variant="text"
                          size="small"
                          :disabled="outputRows.length === 1"
                          @click="removeOutputRow(index)"
                        />
                      </v-col>
                    </v-row>
                    <v-textarea
                      v-model="row.description"
                      label="説明 (任意)"
                      rows="2"
                      auto-grow
                      hide-details
                      class="mt-2"
                    />
                  </div>
                  <div class="d-flex justify-end">
                    <v-btn
                      variant="tonal"
                      size="small"
                      prepend-icon="mdi-plus"
                      @click="addOutputRow"
                    >
                      出力を追加
                    </v-btn>
                  </div>
                </div>

                <v-alert
                  v-if="validationMessages.length"
                  type="warning"
                  variant="tonal"
                  class="mt-4"
                >
                  <ul class="validation-list">
                    <li v-for="message in validationMessages" :key="message">
                      {{ message }}
                    </li>
                  </ul>
                </v-alert>

                <div
                  v-if="artifactPreview.length"
                  class="artifact-preview mt-4"
                >
                  <div class="section-title mb-2">
                    生成される成果物ID
                  </div>
                  <v-chip
                    v-for="item in artifactPreview"
                    :key="item.id"
                    class="mr-2 mb-2"
                    variant="outlined"
                    size="small"
                  >
                    {{ item.id }}
                  </v-chip>
                </div>
              </v-form>
            </v-card-text>

            <v-card-actions class="justify-end flex-wrap gap-2">
              <v-btn variant="text" @click="clearSelection">
                クリア
              </v-btn>
              <v-btn
                color="primary"
                :disabled="!canSubmit"
                @click="handleSubmit"
              >
                保存して追加
              </v-btn>
            </v-card-actions>
          </v-card>
        </v-expand-transition>
      </v-card-text>

      <v-divider />

      <v-card-actions class="justify-space-between flex-column flex-md-row">
        <v-btn
          v-if="enableCustomEntry"
          variant="text"
          prepend-icon="mdi-pencil"
          @click="emit('request-custom')"
        >
          手動でステップタイプを指定
        </v-btn>
        <v-spacer />
        <v-btn variant="text" @click="closeDialog">閉じる</v-btn>
      </v-card-actions>
    </v-card>

    <section-merge-step-dialog
      v-model="showSectionMergeDialog"
      :project-entries="projectEntryItems"
      :project-root="props.projectRoot"
      @submit="handleSectionMergeSubmit"
      @cancel="handleSectionMergeCancel"
    />
  </v-dialog>
</template>

<style scoped>
.step-library-card {
  max-height: 90vh;
  display: flex;
  flex-direction: column;
}

.step-card {
  height: 100%;
  padding: 16px;
  border-radius: 12px;
  border: 1px solid rgba(0, 0, 0, 0.05);
  transition: border-color 0.2s, box-shadow 0.2s;
}

.step-card--active {
  border-color: rgb(var(--v-theme-primary));
  box-shadow: 0 0 0 2px rgba(var(--v-theme-primary), 0.15);
}

.step-keywords {
  display: flex;
  flex-wrap: wrap;
}

.category-chips {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
}

.step-config-card {
  border-radius: 16px;
}

.step-config-form {
  display: flex;
  flex-direction: column;
}

.section-title {
  font-size: 0.92rem;
  font-weight: 600;
  color: rgba(0, 0, 0, 0.75);
  margin-bottom: 6px;
}

.input-mode-group {
  margin-bottom: 8px;
}

.output-rows {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.output-row {
  border: 1px solid rgba(0, 0, 0, 0.08);
  border-radius: 12px;
  padding: 12px;
  background: rgba(0, 0, 0, 0.02);
}

.artifact-preview {
  border: 1px dashed rgba(0, 0, 0, 0.15);
  border-radius: 12px;
  padding: 12px;
}

.filesystem-radio-label {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.import-inline {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  align-items: center;
}

.import-destination-field {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.import-destination-field code {
  background: rgba(0, 0, 0, 0.04);
  padding: 2px 6px;
  border-radius: 4px;
  font-size: 0.82rem;
}

.import-destination {
  max-width: 220px;
}

.import-btn {
  text-transform: none;
}

.validation-list {
  margin: 0;
  padding-left: 20px;
}

.gap-3 {
  gap: 12px;
}
</style>
