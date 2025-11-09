/**
 * 機能: テキスト変換処理の型定義
 * 理由: Rustバックエンドの型とTypeScriptの型を完全に対応させる
 * 設計思想:
 *   - Rustのserde形式とTypeScriptのUnion型を一致させる
 *   - 型安全性を確保し、コンパイル時にエラーを検出
 *   - フロントエンドからバックエンドへの呼び出しを型で保護
 */

/**
 * 大文字小文字変換モード
 */
export type CaseMode = 'upper' | 'lower' | 'title' | 'sentence'

/**
 * トリムモード
 */
export type TrimMode = 'both' | 'start' | 'end' | 'lines'

/**
 * テキスト変換ステップ（Rustのenumに対応）
 * 理由: タグ付きユニオン型でRustのserde(tag = "type")と一致
 */
export type TransformStep =
  | {
      type: 'regex_replace'
      pattern: string
      replacement: string
      case_insensitive?: boolean
      multiline?: boolean
    }
  | {
      type: 'case_convert'
      mode: CaseMode
    }
  | {
      type: 'line_filter'
      pattern: string
      keep_matching?: boolean
      use_regex?: boolean
    }
  | {
      type: 'add_line_numbers'
      start_from?: number
      format?: string
    }
  | {
      type: 'trim'
      mode: TrimMode
    }
  | {
      type: 'join'
      separator?: string
    }
  | {
      type: 'remove_empty_lines'
    }
  | {
      type: 'sort_lines'
      descending?: boolean
      case_sensitive?: boolean
    }
  | {
      type: 'remove_duplicate_lines'
      case_sensitive?: boolean
    }
  | {
      type: 'add_prefix'
      prefix: string
      skip_empty_lines?: boolean
    }
  | {
      type: 'add_suffix'
      suffix: string
      skip_empty_lines?: boolean
    }

/**
 * テキスト変換パイプライン
 * 理由: 複数のステップを順序通りに実行する設定
 */
export interface TransformPipeline {
  name: string
  description?: string
  steps: TransformStep[]
  created_at?: string
}

/**
 * テキスト変換リクエスト
 */
export interface TransformTextRequest {
  input: string
  steps: TransformStep[]
}

/**
 * テキスト変換レスポンス
 */
export interface TransformTextResponse {
  output: string
  steps_processed: number
  processing_time_ms: number
}

/**
 * パイプライン実行リクエスト
 */
export interface RunPipelineRequest {
  input: string
  pipeline: TransformPipeline
}

/**
 * ステップ実行ログ
 * 理由: 各ステップの実行結果を詳細に記録
 */
export interface StepLog {
  step_number: number
  step_name: string
  success: boolean
  message?: string
  processing_time_ms: number
}

/**
 * パイプライン実行レスポンス（詳細ログ付き）
 */
export interface RunPipelineResponse {
  output: string
  pipeline_name: string
  steps_processed: number
  processing_time_ms: number
  step_logs: StepLog[]
}

/**
 * パイプライン保存リクエスト
 */
export interface SavePipelineRequest {
  pipeline: TransformPipeline
  path: string
}

/**
 * パイプライン保存レスポンス
 */
export interface SavePipelineResponse {
  path: string
  message: string
}

/**
 * パイプライン読み込みリクエスト
 */
export interface LoadPipelineRequest {
  path: string
}

/**
 * パイプライン読み込みレスポンス
 */
export interface LoadPipelineResponse {
  pipeline: TransformPipeline
}

/**
 * ファイル読み込みリクエスト
 */
export interface ReadFileRequest {
  path: string
  encoding?: string
}

/**
 * ファイル読み込みレスポンス
 */
export interface ReadFileResponse {
  content: string
  path: string
}

/**
 * 複数ファイル読み込みリクエスト
 */
export interface ReadMultipleFilesRequest {
  paths: string[]
}

/**
 * ファイル内容
 */
export interface FileContent {
  path: string
  content: string
}

/**
 * ファイルエラー
 */
export interface FileError {
  path: string
  error: string
}

/**
 * 複数ファイル読み込みレスポンス
 */
export interface ReadMultipleFilesResponse {
  files: FileContent[]
  errors: FileError[]
}

/**
 * ファイル書き込みリクエスト
 */
export interface WriteFileRequest {
  path: string
  content: string
  create_backup?: boolean
  encoding?: string
}

/**
 * ファイル書き込みレスポンス
 */
export interface WriteFileResponse {
  path: string
  backup_path?: string
  message: string
}

/**
 * ステップ表示用のヘルパー型
 * 理由: UI表示用の追加情報
 */
export type TransformStepWithId = TransformStep & {
  id: string
  enabled?: boolean
}

/**
 * ステップ種類のラベルマップ
 * 理由: UI表示用の日本語ラベル
 */
export const STEP_TYPE_LABELS: Record<TransformStep['type'], string> = {
  regex_replace: '正規表現置換',
  case_convert: '大文字小文字変換',
  line_filter: '行フィルタリング',
  add_line_numbers: '行番号追加',
  trim: 'トリム（空白削除）',
  join: 'テキスト結合',
  remove_empty_lines: '空行削除',
  sort_lines: '行の並び替え',
  remove_duplicate_lines: '重複行削除',
  add_prefix: 'プレフィックス追加',
  add_suffix: 'サフィックス追加',
}

/**
 * 大文字小文字変換モードのラベルマップ
 */
export const CASE_MODE_LABELS: Record<CaseMode, string> = {
  upper: '大文字',
  lower: '小文字',
  title: 'タイトルケース',
  sentence: 'センテンスケース',
}

/**
 * トリムモードのラベルマップ
 */
export const TRIM_MODE_LABELS: Record<TrimMode, string> = {
  both: '両端',
  start: '先頭',
  end: '末尾',
  lines: '各行',
}
