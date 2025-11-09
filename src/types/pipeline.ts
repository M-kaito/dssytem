/**
 * パイプライン実行関連の型定義
 *
 * 機能: MonacoエディタとRustパイプライン間のデータ構造を統一
 * 理由: フロント/バックエンド間のI/Fを整理し、型安全に保つ
 */

export type PipelineInputMode = 'artifact' | 'project' | 'external'

export interface PipelineArtifact {
  id: string
  slot: string
  label?: string
  pattern?: string
  description?: string
}

export interface PipelineStepMeta {
  input?: {
    mode: PipelineInputMode
    sourceId?: string
    path?: string
  }
  notes?: string
}

/**
 * パイプラインステップ
 * params には TransformStep 相当の設定を格納
 */
export interface PipelineStep {
  id: string
  name?: string
  type: string
  enabled: boolean
  params: Record<string, unknown>
  tags?: string[]
  inputs?: string[]
  outputs?: PipelineArtifact[]
  meta?: PipelineStepMeta
}

export interface ProjectMeta {
  project_name?: string
  template?: string
  created_at?: string
  author?: string
  encoding?: string
  newline?: 'lf' | 'crlf'
}

export interface TargetConfig {
  include: string[]
  exclude?: string[]
}

export interface OutputSettings {
  format?: 'markdown' | 'txt' | 'xml'
  path?: string
  keep_intermediate?: boolean
}

export interface PipelineDocument {
  version: number
  meta: ProjectMeta
  targets: TargetConfig
  pipeline: Array<{
    id?: string
    name?: string
    type: string
    params: Record<string, unknown>
    tags?: string[]
    inputs?: string[]
    outputs?: PipelineArtifact[]
    meta?: PipelineStepMeta
  }>
  output: OutputSettings
}

export interface RecordedStepPayload {
  ts: number
  type: string
  params: Record<string, unknown>
  name?: string
  tags?: string[]
  inputs?: string[]
  outputs?: PipelineArtifact[]
  meta?: PipelineStepMeta
}

export interface RunnerOutputEntry {
  path: string
  status: string
  message?: string
}

export interface RunnerReport {
  started_at: string
  finished_at: string
  files_total: number
  steps_total: number
  success: number
  failed: number
  outputs: RunnerOutputEntry[]
  logs_path: string
}

/**
 * ステップログ
 */
export interface PipelineLog {
  stepIndex: number
  stepType: string
  durationMs: number
  success: boolean
  message?: string
  error?: string
}

/**
 * パイプライン実行結果
 */
export interface PipelineResult {
  output: string
  logs: PipelineLog[]
}

/**
 * パイプライン実行ステータス
 */
export interface PipelineExecutionState {
  running: boolean
  lastRunAt?: string
  error?: string | null
}

/**
 * 手動操作の履歴ファイル構造
 */
export interface PipelineHistoryFile {
  session_id: string
  editor_file: string
  steps: RecordedStepPayload[]
}

/**
 * UI表示用に整形した履歴エントリ
 */
export interface PipelineHistoryEntry {
  sessionId: string
  editorFile: string
  filePath: string
  fileName: string
  steps: RecordedStepPayload[]
  stepCount: number
  updatedAtLabel: string
  updatedAtTs: number
  createdAtLabel: string
  createdAtTs: number
}
