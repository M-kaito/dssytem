<!--
  StepEditor - 変換ステップエディタ

  機能: 変換ステップの作成/編集UI
  理由: ステップの種類に応じた適切な入力フォームを提供
  設計思想:
    - ステップ種類に応じた動的フォーム
    - バリデーション機能
    - プレビュー機能
-->

<script setup lang="ts">
import { ref, computed, watch } from 'vue'
import type {
  TransformStep,
  CaseMode,
  TrimMode,
} from '@/types/text-transform'
import {
  STEP_TYPE_LABELS,
  CASE_MODE_LABELS,
  TRIM_MODE_LABELS,
} from '@/types/text-transform'

/**
 * Props定義
 */
interface Props {
  modelValue: boolean // ダイアログの表示状態
  step?: TransformStep // 編集するステップ（新規の場合はundefined）
}

const props = withDefaults(defineProps<Props>(), {
  step: undefined,
})

/**
 * Emits定義
 */
interface Emits {
  (e: 'update:modelValue', value: boolean): void
  (e: 'save', step: TransformStep): void
  (e: 'close'): void
}

const emit = defineEmits<Emits>()

/**
 * ステップ種類の選択肢
 */
const stepTypes = computed(() => {
  return Object.entries(STEP_TYPE_LABELS).map(([value, label]) => ({
    value,
    label,
  }))
})

/**
 * 大文字小文字変換モードの選択肢
 */
const caseModes = computed(() => {
  return Object.entries(CASE_MODE_LABELS).map(([value, label]) => ({
    value: value as CaseMode,
    label,
  }))
})

/**
 * トリムモードの選択肢
 */
const trimModes = computed(() => {
  return Object.entries(TRIM_MODE_LABELS).map(([value, label]) => ({
    value: value as TrimMode,
    label,
  }))
})

/**
 * 編集フォームの状態
 */
const selectedType = ref<TransformStep['type']>('regex_replace')

// 正規表現置換
const regexPattern = ref<string>('')
const regexReplacement = ref<string>('')
const regexCaseInsensitive = ref<boolean>(false)
const regexMultiline = ref<boolean>(false)

// 大文字小文字変換
const caseMode = ref<CaseMode>('upper')

// 行フィルタリング
const lineFilterPattern = ref<string>('')
const lineFilterKeepMatching = ref<boolean>(true)
const lineFilterUseRegex = ref<boolean>(false)

// 行番号追加
const lineNumberStartFrom = ref<number>(1)
const lineNumberFormat = ref<string>('{}: ')

// トリム
const trimMode = ref<TrimMode>('both')

// プレフィックス/サフィックス追加
const prefix = ref<string>('')
const suffix = ref<string>('')
const skipEmptyLines = ref<boolean>(false)

// 行の並び替え
const sortDescending = ref<boolean>(false)
const sortCaseSensitive = ref<boolean>(true)

// 重複行削除
const duplicateCaseSensitive = ref<boolean>(true)

/**
 * ダイアログ表示状態の計算プロパティ
 */
const showDialog = computed({
  get: () => props.modelValue,
  set: (value) => emit('update:modelValue', value),
})

/**
 * 編集中かどうか
 */
const isEditing = computed(() => props.step !== undefined)

/**
 * ダイアログタイトル
 */
const dialogTitle = computed(() =>
  isEditing.value ? 'ステップを編集' : 'ステップを追加'
)

/**
 * propsのstepが変更されたらフォームを初期化
 */
watch(
  () => props.step,
  (newStep) => {
    if (newStep) {
      loadStepToForm(newStep)
    } else {
      resetForm()
    }
  },
  { immediate: true }
)

/**
 * ステップをフォームに読み込む
 *
 * @param step - 読み込むステップ
 */
function loadStepToForm(step: TransformStep) {
  selectedType.value = step.type

  switch (step.type) {
    case 'regex_replace':
      regexPattern.value = step.pattern
      regexReplacement.value = step.replacement
      regexCaseInsensitive.value = step.case_insensitive || false
      regexMultiline.value = step.multiline || false
      break

    case 'case_convert':
      caseMode.value = step.mode
      break

    case 'line_filter':
      lineFilterPattern.value = step.pattern
      lineFilterKeepMatching.value = step.keep_matching ?? true
      lineFilterUseRegex.value = step.use_regex ?? false
      break

    case 'add_line_numbers':
      lineNumberStartFrom.value = step.start_from || 1
      lineNumberFormat.value = step.format || '{}: '
      break

    case 'trim':
      trimMode.value = step.mode
      break

    case 'add_prefix':
      prefix.value = step.prefix
      skipEmptyLines.value = step.skip_empty_lines ?? false
      break

    case 'add_suffix':
      suffix.value = step.suffix
      skipEmptyLines.value = step.skip_empty_lines ?? false
      break

    case 'sort_lines':
      sortDescending.value = step.descending ?? false
      sortCaseSensitive.value = step.case_sensitive ?? true
      break

    case 'remove_duplicate_lines':
      duplicateCaseSensitive.value = step.case_sensitive ?? true
      break
  }
}

/**
 * フォームをリセット
 */
function resetForm() {
  selectedType.value = 'regex_replace'
  regexPattern.value = ''
  regexReplacement.value = ''
  regexCaseInsensitive.value = false
  regexMultiline.value = false
  caseMode.value = 'upper'
  lineFilterPattern.value = ''
  lineFilterKeepMatching.value = true
  lineFilterUseRegex.value = false
  lineNumberStartFrom.value = 1
  lineNumberFormat.value = '{}: '
  trimMode.value = 'both'
  prefix.value = ''
  suffix.value = ''
  skipEmptyLines.value = false
  sortDescending.value = false
  sortCaseSensitive.value = true
  duplicateCaseSensitive.value = true
}

/**
 * フォームからステップを生成
 */
function createStepFromForm(): TransformStep | null {
  switch (selectedType.value) {
    case 'regex_replace':
      if (!regexPattern.value) return null
      return {
        type: 'regex_replace',
        pattern: regexPattern.value,
        replacement: regexReplacement.value,
        case_insensitive: regexCaseInsensitive.value || undefined,
        multiline: regexMultiline.value || undefined,
      }

    case 'case_convert':
      return {
        type: 'case_convert',
        mode: caseMode.value,
      }

    case 'line_filter':
      if (!lineFilterPattern.value) return null
      return {
        type: 'line_filter',
        pattern: lineFilterPattern.value,
        keep_matching: lineFilterKeepMatching.value || undefined,
        use_regex: lineFilterUseRegex.value || undefined,
      }

    case 'add_line_numbers':
      return {
        type: 'add_line_numbers',
        start_from: lineNumberStartFrom.value !== 1 ? lineNumberStartFrom.value : undefined,
        format: lineNumberFormat.value !== '{}: ' ? lineNumberFormat.value : undefined,
      }

    case 'trim':
      return {
        type: 'trim',
        mode: trimMode.value,
      }

    case 'join':
      return {
        type: 'join',
        separator: undefined,
      }

    case 'remove_empty_lines':
      return {
        type: 'remove_empty_lines',
      }

    case 'sort_lines':
      return {
        type: 'sort_lines',
        descending: sortDescending.value || undefined,
        case_sensitive: sortCaseSensitive.value !== true ? sortCaseSensitive.value : undefined,
      }

    case 'remove_duplicate_lines':
      return {
        type: 'remove_duplicate_lines',
        case_sensitive: duplicateCaseSensitive.value !== true ? duplicateCaseSensitive.value : undefined,
      }

    case 'add_prefix':
      if (!prefix.value) return null
      return {
        type: 'add_prefix',
        prefix: prefix.value,
        skip_empty_lines: skipEmptyLines.value || undefined,
      }

    case 'add_suffix':
      if (!suffix.value) return null
      return {
        type: 'add_suffix',
        suffix: suffix.value,
        skip_empty_lines: skipEmptyLines.value || undefined,
      }

    default:
      return null
  }
}

/**
 * 保存可能かどうか
 */
const canSave = computed(() => {
  switch (selectedType.value) {
    case 'regex_replace':
      return regexPattern.value.length > 0
    case 'line_filter':
      return lineFilterPattern.value.length > 0
    case 'add_prefix':
      return prefix.value.length > 0
    case 'add_suffix':
      return suffix.value.length > 0
    default:
      return true
  }
})

/**
 * 保存処理
 */
function handleSave() {
  const step = createStepFromForm()
  if (step) {
    emit('save', step)
  }
}

/**
 * キャンセル処理
 */
function handleCancel() {
  showDialog.value = false
  emit('close')
}
</script>

<template>
  <v-dialog v-model="showDialog" max-width="800" persistent>
    <v-card>
      <v-card-title class="text-h5 pa-6">
        {{ dialogTitle }}
      </v-card-title>

      <v-divider></v-divider>

      <v-card-text class="pa-6">
        <!-- ステップ種類選択 -->
        <v-select
          v-model="selectedType"
          :items="stepTypes"
          item-title="label"
          item-value="value"
          label="変換種類"
          variant="outlined"
          class="mb-4"
        ></v-select>

        <!-- 正規表現置換 -->
        <div v-if="selectedType === 'regex_replace'">
          <v-text-field
            v-model="regexPattern"
            label="正規表現パターン"
            variant="outlined"
            class="mb-4"
            required
          ></v-text-field>

          <v-text-field
            v-model="regexReplacement"
            label="置換後の文字列"
            variant="outlined"
            class="mb-4"
          ></v-text-field>

          <v-checkbox
            v-model="regexCaseInsensitive"
            label="大文字小文字を区別しない"
            density="compact"
          ></v-checkbox>

          <v-checkbox
            v-model="regexMultiline"
            label="複数行モード"
            density="compact"
          ></v-checkbox>
        </div>

        <!-- 大文字小文字変換 -->
        <div v-if="selectedType === 'case_convert'">
          <v-select
            v-model="caseMode"
            :items="caseModes"
            item-title="label"
            item-value="value"
            label="変換モード"
            variant="outlined"
          ></v-select>
        </div>

        <!-- 行フィルタリング -->
        <div v-if="selectedType === 'line_filter'">
          <v-text-field
            v-model="lineFilterPattern"
            label="フィルタパターン"
            variant="outlined"
            class="mb-4"
            required
          ></v-text-field>

          <v-checkbox
            v-model="lineFilterKeepMatching"
            label="マッチした行を残す（オフの場合は削除）"
            density="compact"
          ></v-checkbox>

          <v-checkbox
            v-model="lineFilterUseRegex"
            label="正規表現を使用"
            density="compact"
          ></v-checkbox>
        </div>

        <!-- 行番号追加 -->
        <div v-if="selectedType === 'add_line_numbers'">
          <v-text-field
            v-model.number="lineNumberStartFrom"
            label="開始番号"
            variant="outlined"
            type="number"
            class="mb-4"
          ></v-text-field>

          <v-text-field
            v-model="lineNumberFormat"
            label="フォーマット（{}が行番号に置換されます）"
            variant="outlined"
            placeholder="{}: "
          ></v-text-field>
        </div>

        <!-- トリム -->
        <div v-if="selectedType === 'trim'">
          <v-select
            v-model="trimMode"
            :items="trimModes"
            item-title="label"
            item-value="value"
            label="トリムモード"
            variant="outlined"
          ></v-select>
        </div>

        <!-- 行の並び替え -->
        <div v-if="selectedType === 'sort_lines'">
          <v-checkbox
            v-model="sortDescending"
            label="降順（大きい順）"
            density="compact"
          ></v-checkbox>

          <v-checkbox
            v-model="sortCaseSensitive"
            label="大文字小文字を区別"
            density="compact"
          ></v-checkbox>
        </div>

        <!-- 重複行削除 -->
        <div v-if="selectedType === 'remove_duplicate_lines'">
          <v-checkbox
            v-model="duplicateCaseSensitive"
            label="大文字小文字を区別"
            density="compact"
          ></v-checkbox>
        </div>

        <!-- プレフィックス追加 -->
        <div v-if="selectedType === 'add_prefix'">
          <v-text-field
            v-model="prefix"
            label="プレフィックス"
            variant="outlined"
            class="mb-4"
            required
          ></v-text-field>

          <v-checkbox
            v-model="skipEmptyLines"
            label="空行をスキップ"
            density="compact"
          ></v-checkbox>
        </div>

        <!-- サフィックス追加 -->
        <div v-if="selectedType === 'add_suffix'">
          <v-text-field
            v-model="suffix"
            label="サフィックス"
            variant="outlined"
            class="mb-4"
            required
          ></v-text-field>

          <v-checkbox
            v-model="skipEmptyLines"
            label="空行をスキップ"
            density="compact"
          ></v-checkbox>
        </div>

        <!-- パラメータ不要なステップ -->
        <div
          v-if="
            selectedType === 'join' ||
            selectedType === 'remove_empty_lines'
          "
        >
          <v-alert type="info" variant="tonal">
            このステップには追加のパラメータは不要です
          </v-alert>
        </div>
      </v-card-text>

      <v-divider></v-divider>

      <v-card-actions class="pa-6">
        <v-spacer></v-spacer>
        <v-btn color="grey" variant="outlined" @click="handleCancel">
          キャンセル
        </v-btn>
        <v-btn
          color="primary"
          :disabled="!canSave"
          @click="handleSave"
        >
          保存
        </v-btn>
      </v-card-actions>
    </v-card>
  </v-dialog>
</template>

<style scoped lang="css">
/* このコンポーネント特有のスタイルは必要に応じて追加 */
</style>
