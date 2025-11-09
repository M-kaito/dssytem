/**
 * 機能: ファイルプール方式パイプラインの型定義
 * 理由: Rustバックエンドとの型安全な通信
 * 設計思想:
 *   - Rust側の型定義と完全に対応
 *   - serde互換の構造
 */

/**
 * ファイルプール
 * 機能: パイプライン実行中のファイル群を管理
 */
export type FilePool = {
  files: Record<string, FileEntry>
}

/**
 * ファイルエントリ
 * 機能: ファイルプール内の個別ファイル情報
 */
export type FileEntry = {
  id: string
  name: string
  content: string
  source: FileSource
  created_at: string
}

/**
 * ファイルの由来
 */
export type FileSource =
  | { type: 'loaded'; path: string }
  | { type: 'generated'; step_index: number; operation: string }

/**
 * ファイルプール方式のパイプラインステップ
 */
export type FilePoolStep =
  | LoadFileStep
  | SplitByTagStep
  | ReplaceStep
  | MergeStep
  | DeleteRangeStep
  | SectionMergeStep
  | SaveFileStep

/**
 * ファイル読み込みステップ
 */
export type LoadFileStep = {
  type: 'load_file'
  path: string
  file_id: string
  encoding?: string
}

/**
 * セクション統合ステップ
 * 機能: 複数ファイルからタグ範囲を抽出しキー単位でファイル生成
 */
export type SectionMergeStep = {
  type: 'section_merge'
  input_files: string[]
  start_tag: string
  end_tag: string
  regex_mode?: boolean
  key_prefix?: string
  fill_missing?: boolean
  output_prefix?: string
}

/**
 * タグによるファイル分割ステップ
 */
export type SplitByTagStep = {
  type: 'split_by_tag'
  input_file: string
  start_tag: string
  end_tag: string
  output_mode: SplitOutputMode
}

/**
 * 検索置換ステップ
 */
export type ReplaceStep = {
  type: 'replace'
  input_file: string
  pattern: string
  replacement: string
  is_regex?: boolean
  multiline?: boolean
  output_mode: ReplaceOutputMode
}

/**
 * ファイルマージステップ
 */
export type MergeStep = {
  type: 'merge'
  base_file: string
  source_file: string
  start_tag: string
  end_tag: string
  insert_tag: string
  output_file: string
}

/**
 * タグ範囲削除ステップ
 */
export type DeleteRangeStep = {
  type: 'delete_range'
  input_file: string
  start_tag: string
  end_tag: string
  output_mode: DeleteOutputMode
}

/**
 * ファイル保存ステップ
 */
export type SaveFileStep = {
  type: 'save_file'
  file_id: string
  path: string
  encoding?: string
  overwrite?: boolean
}

/**
 * 分割時の出力モード
 */
export type SplitOutputMode = {
  mode: 'auto'
  prefix: string
}

/**
 * 置換時の出力モード
 */
export type ReplaceOutputMode =
  | { mode: 'in_place' }
  | { mode: 'new_file'; file_id: string }

/**
 * 削除時の出力モード
 */
export type DeleteOutputMode =
  | { mode: 'in_place' }
  | { mode: 'new_file'; file_id: string }

/**
 * ステップ実行結果
 */
export type StepResult = {
  step_index: number
  step_type: string
  success: boolean
  input_files: string[]
  output_files: string[]
  changes_summary: string
  duration_ms: number
  error?: string
}

/**
 * パイプライン実行結果
 */
export type PipelineResult = {
  file_pool: FilePool
  step_results: StepResult[]
  total_duration_ms: number
}

/**
 * プレビュー結果
 */
export type PreviewStepResponse = {
  file_pool: FilePool
  result: StepResult
}

/**
 * ステップタイプのラベル（日本語）
 */
export const FILE_POOL_STEP_LABELS: Record<string, string> = {
  load_file: 'ファイル読み込み',
  split_by_tag: 'タグ分割',
  replace: '検索置換',
  merge: 'マージ',
  delete_range: 'タグ範囲削除',
  section_merge: 'セクション統合',
  save_file: 'ファイル保存',
}

/**
 * 出力モードのラベル（日本語）
 */
export const OUTPUT_MODE_LABELS = {
  in_place: 'その場更新',
  new_file: '新規ファイル',
  auto: '自動生成',
} as const

/**
 * パイプライン実行モード
 * 機能: パイプライン実行の種類を定義
 */
export type PipelineExecutionMode = 'preview' | 'stepwise' | 'full'

/**
 * ファイルプールのスナップショット
 * 機能: 特定の時点でのファイルプール状態を保存
 * 理由: 段階的実行で各ステップ実行後の状態を履歴として保持
 */
export type FilePoolSnapshot = {
  stepIndex: number // -1 = 初期状態, 0 = ステップ1実行後
  filePool: FilePool
  timestamp: string
  changesSummary: string
}

/**
 * パイプライン実行状態
 * 機能: パイプラインの進行状況を追跡
 * 理由: ユーザーがステップを前後に移動できるように状態を保持
 */
export type PipelineExecutionState = {
  currentStepIndex: number // -1 = 未実行, 0 = ステップ1完了, ...
  mode: PipelineExecutionMode
  stateHistory: FilePoolSnapshot[]
  executedSteps: StepResult[]
  lastExecutedAt: string | null
}

/**
 * ファイル表示状態
 * 機能: UIでのファイル表示方法を決定
 * 理由: ファイルの生成状況や変更状態を視覚的に区別
 */
export type FileDisplayState =
  | 'initial' // 初期ファイル（青色）
  | 'generated' // 生成済みファイル（緑色）
  | 'pending' // 未生成の予定ファイル（グレー、点線）
  | 'modified' // 変更されたファイル（黄色）
  | 'deleted' // 削除予定ファイル（赤色、打ち消し線）

/**
 * ファイル表示メタデータ
 * 機能: UIでの表示制御情報
 * 理由: どのステップでファイルが生成・変更されたかを追跡
 */
export type FileDisplayMetadata = {
  fileId: string
  state: FileDisplayState
  generatedAtStep?: number // どのステップで生成されたか（0-indexed）
  modifiedAtSteps?: number[] // どのステップで変更されたか
  willBeDeletedAtStep?: number // どのステップで削除される予定か
  willBeCreatedAtStep?: number // どのステップで生成される予定か
}
