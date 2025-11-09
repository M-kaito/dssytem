/**
 * Monaco ↔ Rust パイプライン橋渡し
 *
 * 機能: Monacoエディタの内容をRustパイプラインに渡して結果を取得
 * 理由: エディタとパイプライン処理を疎結合に保つ
 */

import { ref } from 'vue'
import { TextTransformAPI } from '@/api/text-transform'
import { SectionMergerAPI } from '@/api/section-merger'
import { FileAPI } from '@/api/file'
import type { PipelineResult, PipelineStep, PipelineLog } from '@/types/pipeline'
import type { TransformStep } from '@/types/text-transform'
import type {
  SectionMergeStepParams,
  SectionMergeInputFile,
} from '@/types/section-merger'

const NON_EXECUTABLE_STEP_TYPES = new Set(['export_file', 'input_collect'])

const SECTION_MERGE_TYPE = 'section_merge'

type PipelineRunMode = 'execute' | 'preview'

interface PipelineContextOptions {
  projectRoot?: string | null
}

interface SectionMergeResult {
  updatedText?: string
  log: PipelineLog
}

function toTransformStep(step: PipelineStep): TransformStep {
  return {
    type: step.type as TransformStep['type'],
    ...(step.params as Record<string, unknown>),
  } as TransformStep
}

export function useMonacoPipelineBridge() {
  const running = ref(false)
  const lastResult = ref<PipelineResult | null>(null)
  const lastError = ref<string | null>(null)

  async function execute(
    content: string,
    steps: PipelineStep[],
    options: PipelineContextOptions = {}
  ) {
    running.value = true
    lastError.value = null
    try {
      const result = await runPipelineInternal('execute', content, steps, options)
      if (result) {
        lastResult.value = result
      }
      return result
    } catch (error) {
      lastError.value = error instanceof Error ? error.message : String(error)
      return null
    } finally {
      running.value = false
    }
  }

  async function preview(
    content: string,
    steps: PipelineStep[],
    options: PipelineContextOptions = {}
  ) {
    try {
      const result = await runPipelineInternal('preview', content, steps, options)
      if (result) {
        lastResult.value = result
      }
      return result
    } catch (error) {
      lastError.value = error instanceof Error ? error.message : String(error)
      return null
    }
  }

  async function previewSubset(
    content: string,
    steps: PipelineStep[],
    options: PipelineContextOptions = {}
  ) {
    return runPipelineInternal('preview', content, steps, options)
  }

  function reset() {
    lastResult.value = null
    lastError.value = null
  }

  async function runPipelineInternal(
    mode: PipelineRunMode,
    content: string,
    steps: PipelineStep[],
    options: PipelineContextOptions
  ): Promise<PipelineResult | null> {
    const enabledSteps = steps.filter((step) => step.enabled !== false)
    if (!enabledSteps.length) {
      return {
        output: content,
        logs: [],
      }
    }

    const logs: PipelineLog[] = []
    let workingText = content
    let hasExecuted = false

    const textChunk: Array<{ step: PipelineStep; index: number }> = []

    const flushTextChunk = async () => {
      if (!textChunk.length) return
      const transformSteps = textChunk.map(({ step }) => toTransformStep(step))
      const runner =
        mode === 'execute' ? TextTransformAPI.runPipeline : TextTransformAPI.previewTransform

      const response = await runner({
        input: workingText,
        pipeline: {
          name: 'Workspace Pipeline',
          steps: transformSteps,
        },
      })

      if (!response.success) {
        throw new Error(response.error)
      }

      hasExecuted = true
      workingText = response.data.output
      response.data.step_logs.forEach((log, chunkIndex) => {
        const entry = textChunk[chunkIndex]
        logs.push({
          stepIndex: entry.index,
          stepType: entry.step.type,
          durationMs: log.processing_time_ms,
          success: log.success,
          message: log.message,
          error: log.success ? undefined : log.message,
        })
      })
      textChunk.length = 0
    }

    for (let index = 0; index < enabledSteps.length; index += 1) {
      const step = enabledSteps[index]
      if (NON_EXECUTABLE_STEP_TYPES.has(step.type)) {
        continue
      }

      if (step.type === SECTION_MERGE_TYPE) {
        await flushTextChunk()
        const sectionResult = await runSectionMergeStep(step, index, options)
        if (sectionResult.updatedText !== undefined) {
          workingText = sectionResult.updatedText
        }
        logs.push(sectionResult.log)
        hasExecuted = true
        continue
      }

      textChunk.push({ step, index })
    }

    await flushTextChunk()

    if (!hasExecuted) {
      return {
        output: content,
        logs: [],
      }
    }

    return {
      output: workingText,
      logs: logs.sort((a, b) => a.stepIndex - b.stepIndex),
    }
  }

  async function runSectionMergeStep(
    step: PipelineStep,
    stepIndex: number,
    options: PipelineContextOptions
  ): Promise<SectionMergeResult> {
    const startedAt = performance.now()
    const params = normalizeSectionMergeParams(step.params)

    const sources = params.input_files.map((file, idx) =>
      toSectionSource(file, idx, options.projectRoot)
    )

    const request = {
      sources,
      extractor: {
        start_tag: params.start_tag,
        end_tag: params.end_tag,
        regex_mode: params.regex_mode,
      },
      options: {
        fill_missing: params.fill_missing,
        key_prefix: params.key_prefix,
      },
    }

    const response = await SectionMergerAPI.merge(request)
    if (!response.success) {
      throw new Error(response.error)
    }

    const mergeResult = response.data
    let updatedText: string | undefined

    if (params.output_mode === 'single_file') {
      updatedText = buildSingleFileOutput(mergeResult.files, params.single_file_template)
    }

    await maybeExportSections(mergeResult.files, params, updatedText, options)

    const duration = performance.now() - startedAt
    const countsSummary = mergeResult.source_counts
      ?.map((entry) => `${entry.source_name}:${entry.sections_found}`)
      .join(', ')
    const log: PipelineLog = {
      stepIndex,
      stepType: SECTION_MERGE_TYPE,
      durationMs: Math.round(duration),
      success: true,
      message: `セクション ${mergeResult.files.length} 件 / 欠損 ${
        mergeResult.missing_entries.length
      } 件${countsSummary ? ` / 検出数 ${countsSummary}` : ''}`,
    }

    return { updatedText, log }
  }

  return {
    running,
    lastResult,
    lastError,
    execute,
    preview,
    previewSubset,
    reset,
  }
}

function normalizeSectionMergeParams(raw: unknown): SectionMergeStepParams {
  const params = (raw ?? {}) as Partial<SectionMergeStepParams>
  if (!Array.isArray(params.input_files) || params.input_files.length === 0) {
    throw new Error('SectionMerger: 入力ファイルを1件以上設定してください')
  }
  if (!params.start_tag || !params.end_tag) {
    throw new Error('SectionMerger: 開始タグと終了タグを設定してください')
  }

  return {
    input_files: params.input_files,
    start_tag: params.start_tag,
    end_tag: params.end_tag,
    regex_mode: params.regex_mode ?? false,
    key_prefix: params.key_prefix,
    fill_missing: params.fill_missing ?? true,
    output_mode: params.output_mode ?? 'per_section',
    single_file_template: params.single_file_template ?? 'stacked',
    export: params.export,
  }
}

function toSectionSource(
  file: SectionMergeInputFile,
  index: number,
  projectRoot?: string | null
) {
  return {
    source_name: file.label || `source_${index + 1}`,
    path: resolveAbsolutePath(file.path, projectRoot),
  }
}

function resolveAbsolutePath(path: string, projectRoot?: string | null) {
  if (!path) return path
  if (/^([a-zA-Z]:\\|\\\\|\/)/.test(path)) {
    return path
  }
  if (!projectRoot) {
    return path
  }
  const normalizedRoot = projectRoot.replace(/[/\\]+$/, '')
  const relative = path.replace(/^[/\\]+/, '')
  return `${normalizedRoot}/${relative}`.replace(/\\/g, '/')
}

function buildSingleFileOutput(
  files: Array<{ content: string }>,
  template: SectionMergeStepParams['single_file_template']
) {
  if (template === 'raw') {
    return files.map((file) => file.content.trim()).join('\n\n')
  }
  return files.map((file) => file.content.trim()).join('\n')
}

async function maybeExportSections(
  files: Array<{ key: string; file_name: string; content: string }>,
  params: SectionMergeStepParams,
  singleFileText: string | undefined,
  options: PipelineContextOptions
) {
  if (!params.export || params.export.mode === 'none') {
    return
  }
  if (params.export.mode === 'per_section') {
    const directory = resolveAbsolutePath(params.export.directory ?? '', options.projectRoot)
    const pattern = params.export.file_pattern || '{key}.txt'
    let index = 1
    for (const file of files) {
      const filePath = buildPerSectionPath(directory, pattern, file, index)
      const result = await FileAPI.writeFile(filePath, file.content, { createBackup: false })
      if (!result.success) {
        throw new Error(`ファイルの書き出しに失敗しました: ${result.error}`)
      }
      index += 1
    }
    return
  }

  if (params.export.mode === 'single_file' && singleFileText !== undefined) {
    const path = resolveAbsolutePath(
      params.export.single_file_path ?? 'section_merge.txt',
      options.projectRoot
    )
    const result = await FileAPI.writeFile(path, singleFileText, { createBackup: false })
    if (!result.success) {
      throw new Error(`ファイルの書き出しに失敗しました: ${result.error}`)
    }
  }
}

function buildPerSectionPath(
  directory: string,
  pattern: string,
  file: { key: string; file_name: string },
  index: number
) {
  const safeDir = directory.replace(/[/\\]+$/, '')
  const tokenized = pattern
    .replace(/\{key\}/gi, file.key)
    .replace(/\{index\}/gi, index.toString().padStart(3, '0'))
  const hasExtension = /\.[a-z0-9]+$/i.test(tokenized)
  const fileName = tokenized || file.file_name || `${file.key}.txt`
  const finalName = hasExtension ? fileName : `${fileName}.txt`
  return `${safeDir}/${finalName}`.replace(/\\/g, '/')
}
