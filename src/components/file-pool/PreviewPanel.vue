<!--
  PreviewPanel - プレビュー・操作パネル

  機能: 4種類の操作（タグ分割・検索置換・マージ・削除）のフォームとプレビュー
  理由: 操作内容を設定し、パイプラインに挿入する前にプレビュー確認
  設計思想: ワイヤーフレームの「プレビュー」セクションを実装
-->

<script setup lang="ts">
import { ref, computed } from 'vue'
import type { FilePoolStep, FilePool, StepResult } from '@/types/file-pool'
import PreviewResultDialog from './PreviewResultDialog.vue'

/**
 * Props
 */
defineProps<{
  filePool: Record<string, unknown>
  availableFiles: string[]
}>()

/**
 * Emits
 */
const emit = defineEmits<{
  insertToPipeline: [step: FilePoolStep]
  preview: [step: FilePoolStep, callback: (result: FilePool | null, stepResult: StepResult | null) => void]
}>()

/**
 * 操作タイプ
 */
type OperationType = 'split' | 'replace' | 'merge' | 'delete' | 'section_merge'

const operationType = ref<OperationType>('split')

/**
 * 新規: プレビュー結果ダイアログの状態
 * 理由: プレビュー実行結果を表示するダイアログの管理
 */
const showPreviewDialog = ref(false)
const previewStep = ref<FilePoolStep | null>(null)
const previewResult = ref<FilePool | null>(null)
const previewStepResult = ref<StepResult | null>(null)

/**
 * タグ分割フォーム
 */
const splitForm = ref({
  inputFile: '',
  startTag: '<section>',
  endTag: '</section>',
  outputPrefix: 'sec',
})

/**
 * 検索置換フォーム
 */
const replaceForm = ref({
  inputFile: '',
  pattern: '',
  replacement: '',
  isRegex: false,
  multiline: false,
  outputMode: 'in_place' as 'in_place' | 'new_file',
  newFileId: '',
})

/**
 * マージフォーム
 */
const mergeForm = ref({
  baseFile: '',
  sourceFile: '',
  startTag: '<sec>',
  endTag: '</sec>',
  insertTag: '@INSERT',
  outputFile: 'merged',
})

/**
 * 削除フォーム
 */
const deleteForm = ref({
  inputFile: '',
  startTag: '<delete>',
  endTag: '</delete>',
  outputMode: 'in_place' as 'in_place' | 'new_file',
  newFileId: '',
})

/**
 * セクション統合フォーム
 */
const sectionMergeForm = ref({
  inputFiles: [] as string[],
  startTag: '#本文\\np\\.([0-9]{3})',
  endTag: '</section>',
  regexMode: true,
  keyPrefix: 'p',
  fillMissing: true,
  outputPrefix: '',
})

/**
 * 現在のステップを構築
 */
function buildCurrentStep(): FilePoolStep | null {
  switch (operationType.value) {
    case 'split':
      if (!splitForm.value.inputFile) return null
      return {
        type: 'split_by_tag',
        input_file: splitForm.value.inputFile,
        start_tag: splitForm.value.startTag,
        end_tag: splitForm.value.endTag,
        output_mode: {
          mode: 'auto',
          prefix: splitForm.value.outputPrefix,
        },
      }

    case 'replace':
      if (!replaceForm.value.inputFile) return null
      return {
        type: 'replace',
        input_file: replaceForm.value.inputFile,
        pattern: replaceForm.value.pattern,
        replacement: replaceForm.value.replacement,
        is_regex: replaceForm.value.isRegex,
        multiline: replaceForm.value.multiline,
        output_mode:
          replaceForm.value.outputMode === 'in_place'
            ? { mode: 'in_place' }
            : { mode: 'new_file', file_id: replaceForm.value.newFileId },
      }

    case 'merge':
      if (!mergeForm.value.baseFile || !mergeForm.value.sourceFile) return null
      return {
        type: 'merge',
        base_file: mergeForm.value.baseFile,
        source_file: mergeForm.value.sourceFile,
        start_tag: mergeForm.value.startTag,
        end_tag: mergeForm.value.endTag,
        insert_tag: mergeForm.value.insertTag,
        output_file: mergeForm.value.outputFile,
      }

    case 'delete':
      if (!deleteForm.value.inputFile) return null
      return {
        type: 'delete_range',
        input_file: deleteForm.value.inputFile,
        start_tag: deleteForm.value.startTag,
        end_tag: deleteForm.value.endTag,
        output_mode:
          deleteForm.value.outputMode === 'in_place'
            ? { mode: 'in_place' }
            : { mode: 'new_file', file_id: deleteForm.value.newFileId },
      }

    case 'section_merge':
      if (
        !sectionMergeForm.value.inputFiles.length ||
        !sectionMergeForm.value.startTag.trim() ||
        !sectionMergeForm.value.endTag.trim()
      ) {
        return null
      }
      return {
        type: 'section_merge',
        input_files: [...sectionMergeForm.value.inputFiles],
        start_tag: sectionMergeForm.value.startTag,
        end_tag: sectionMergeForm.value.endTag,
        regex_mode: sectionMergeForm.value.regexMode,
        key_prefix: sectionMergeForm.value.keyPrefix.trim() || undefined,
        fill_missing: sectionMergeForm.value.fillMissing,
        output_prefix: sectionMergeForm.value.outputPrefix.trim() || undefined,
      }

    default:
      return null
  }
}

/**
 * パイプラインに挿入
 */
function insertToPipeline(): void {
  const step = buildCurrentStep()
  if (step) {
    emit('insertToPipeline', step)
  }
}

/**
 * プレビュー実行
 * 機能: ステップをプレビュー実行して結果をダイアログに表示
 * 理由: ユーザーが操作の影響を確認してからパイプラインに追加できる
 */
function executePreview(): void {
  const step = buildCurrentStep()
  if (step) {
    previewStep.value = step

    // 親コンポーネントにプレビュー実行を依頼し、結果を受け取る
    emit('preview', step, (result: FilePool | null, stepResult: StepResult | null) => {
      previewResult.value = result
      previewStepResult.value = stepResult

      if (result) {
        showPreviewDialog.value = true
      }
    })
  }
}

/**
 * 新規: ダイアログからパイプラインに追加
 * 機能: プレビュー結果を確認した後、パイプラインに追加
 * 理由: ワンクリックでダイアログから追加できる
 */
function handleInsertFromDialog(step: FilePoolStep): void {
  emit('insertToPipeline', step)
}

/**
 * フォームが有効か
 */
const isFormValid = computed(() => {
  return buildCurrentStep() !== null
})
</script>

<template>
  <v-card elevation="2" class="preview-panel">
    <v-card-title class="d-flex justify-space-between align-center">
      <span>【プレビュー】</span>
      <v-btn
        color="primary"
        size="small"
        prepend-icon="mdi-arrow-right"
        @click="insertToPipeline"
        :disabled="!isFormValid"
      >
        パイプに挿入
      </v-btn>
    </v-card-title>

    <v-divider></v-divider>

    <v-card-text>
      <!-- 操作選択ボタン -->
      <v-btn-toggle
        v-model="operationType"
        color="primary"
        variant="outlined"
        divided
        mandatory
        class="mb-4"
      >
        <v-btn value="split" size="small">タグ分割</v-btn>
        <v-btn value="replace" size="small">検索置換</v-btn>
        <v-btn value="merge" size="small">マージ</v-btn>
        <v-btn value="delete" size="small">削除</v-btn>
        <v-btn value="section_merge" size="small">セクション統合</v-btn>
      </v-btn-toggle>

      <!-- タグ分割フォーム -->
      <div v-if="operationType === 'split'" class="operation-form">
        <v-select
          v-model="splitForm.inputFile"
          :items="availableFiles"
          label="対象ファイル"
          density="compact"
          variant="outlined"
        ></v-select>

        <v-text-field
          v-model="splitForm.startTag"
          label="開始タグ"
          density="compact"
          variant="outlined"
        ></v-text-field>

        <v-text-field
          v-model="splitForm.endTag"
          label="終了タグ"
          density="compact"
          variant="outlined"
        ></v-text-field>

        <v-text-field
          v-model="splitForm.outputPrefix"
          label="出力プレフィックス"
          density="compact"
          variant="outlined"
          hint="例: sec → sec1, sec2, ..."
        ></v-text-field>
      </div>

      <!-- セクション統合フォーム -->
      <div v-if="operationType === 'section_merge'" class="operation-form">
        <v-select
          v-model="sectionMergeForm.inputFiles"
          :items="availableFiles"
          label="入力ファイル（複数可）"
          density="compact"
          variant="outlined"
          multiple
          chips
          closable-chips
        ></v-select>

        <v-text-field
          v-model="sectionMergeForm.startTag"
          label="開始タグ / 正規表現"
          density="compact"
          variant="outlined"
        ></v-text-field>

        <v-text-field
          v-model="sectionMergeForm.endTag"
          label="終了タグ / 正規表現"
          density="compact"
          variant="outlined"
        ></v-text-field>

        <div class="d-flex gap-2">
          <v-checkbox
            v-model="sectionMergeForm.regexMode"
            label="正規表現モード"
            density="compact"
            hide-details
          ></v-checkbox>

          <v-checkbox
            v-model="sectionMergeForm.fillMissing"
            label="欠損ページを空で埋める"
            density="compact"
            hide-details
          ></v-checkbox>
        </div>

        <v-text-field
          v-model="sectionMergeForm.keyPrefix"
          label="キー接頭辞（例: p）"
          density="compact"
          variant="outlined"
        ></v-text-field>

        <v-text-field
          v-model="sectionMergeForm.outputPrefix"
          label="出力ファイルID接頭辞（任意）"
          hint="未入力の場合はキー（p001等）がそのままIDになります"
          density="compact"
          variant="outlined"
          persistent-hint
        ></v-text-field>
      </div>

      <!-- 検索置換フォーム -->
      <div v-if="operationType === 'replace'" class="operation-form">
        <v-select
          v-model="replaceForm.inputFile"
          :items="availableFiles"
          label="対象ファイル"
          density="compact"
          variant="outlined"
        ></v-select>

        <v-text-field
          v-model="replaceForm.pattern"
          label="検索パターン"
          density="compact"
          variant="outlined"
        ></v-text-field>

        <v-text-field
          v-model="replaceForm.replacement"
          label="置換文字列"
          density="compact"
          variant="outlined"
        ></v-text-field>

        <div class="d-flex gap-2">
          <v-checkbox
            v-model="replaceForm.isRegex"
            label="正規表現"
            density="compact"
            hide-details
          ></v-checkbox>

          <v-checkbox
            v-model="replaceForm.multiline"
            label="複数行"
            density="compact"
            hide-details
          ></v-checkbox>
        </div>

        <v-radio-group v-model="replaceForm.outputMode" inline hide-details>
          <v-radio label="その場更新" value="in_place"></v-radio>
          <v-radio label="新規ファイル" value="new_file"></v-radio>
        </v-radio-group>

        <v-text-field
          v-if="replaceForm.outputMode === 'new_file'"
          v-model="replaceForm.newFileId"
          label="新規ファイルID"
          density="compact"
          variant="outlined"
        ></v-text-field>
      </div>

      <!-- マージフォーム -->
      <div v-if="operationType === 'merge'" class="operation-form">
        <v-select
          v-model="mergeForm.baseFile"
          :items="availableFiles"
          label="ベースファイル"
          density="compact"
          variant="outlined"
        ></v-select>

        <v-select
          v-model="mergeForm.sourceFile"
          :items="availableFiles"
          label="マージ元ファイル"
          density="compact"
          variant="outlined"
        ></v-select>

        <v-text-field
          v-model="mergeForm.startTag"
          label="セクション開始タグ"
          density="compact"
          variant="outlined"
        ></v-text-field>

        <v-text-field
          v-model="mergeForm.endTag"
          label="セクション終了タグ"
          density="compact"
          variant="outlined"
        ></v-text-field>

        <v-text-field
          v-model="mergeForm.insertTag"
          label="挿入位置タグ"
          density="compact"
          variant="outlined"
        ></v-text-field>

        <v-text-field
          v-model="mergeForm.outputFile"
          label="出力ファイルID"
          density="compact"
          variant="outlined"
        ></v-text-field>
      </div>

      <!-- 削除フォーム -->
      <div v-if="operationType === 'delete'" class="operation-form">
        <v-select
          v-model="deleteForm.inputFile"
          :items="availableFiles"
          label="対象ファイル"
          density="compact"
          variant="outlined"
        ></v-select>

        <v-text-field
          v-model="deleteForm.startTag"
          label="開始タグ"
          density="compact"
          variant="outlined"
        ></v-text-field>

        <v-text-field
          v-model="deleteForm.endTag"
          label="終了タグ"
          density="compact"
          variant="outlined"
        ></v-text-field>

        <v-radio-group v-model="deleteForm.outputMode" inline hide-details>
          <v-radio label="その場更新" value="in_place"></v-radio>
          <v-radio label="新規ファイル" value="new_file"></v-radio>
        </v-radio-group>

        <v-text-field
          v-if="deleteForm.outputMode === 'new_file'"
          v-model="deleteForm.newFileId"
          label="新規ファイルID"
          density="compact"
          variant="outlined"
        ></v-text-field>
      </div>

      <!-- プレビューボタン -->
      <v-btn
        block
        color="secondary"
        variant="outlined"
        prepend-icon="mdi-eye"
        @click="executePreview"
        :disabled="!isFormValid"
        class="mt-4"
      >
        プレビュー実行
      </v-btn>
    </v-card-text>

    <!-- プレビュー結果ダイアログ -->
    <preview-result-dialog
      v-model="showPreviewDialog"
      :step="previewStep"
      :result="previewResult"
      :step-result="previewStepResult"
      @insert-to-pipeline="handleInsertFromDialog"
    />
  </v-card>
</template>

<style scoped lang="css">
.preview-panel {
  height: 100%;
}

.operation-form {
  display: flex;
  flex-direction: column;
  gap: 12px;
}
</style>
