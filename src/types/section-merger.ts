/**
 * SectionMerger関連の型定義
 *
 * 機能: フロントエンドとRustコマンド間のデータ構造を統一
 * 理由: パイプラインステップからセクション統合ロジックを安全に扱うため
 */

/**
 * タグ抽出設定
 */
export interface SectionExtractorConfig {
  /** 開始タグ（文字列または正規表現） */
  start_tag: string
  /** 終了タグ（文字列または正規表現） */
  end_tag: string
  /** 正規表現モード */
  regex_mode: boolean
}

/**
 * 入力ファイル情報
 */
export interface SectionMergerSource {
  /** 表示名（本文 / 表など） */
  source_name: string
  /** ファイルパス（絶対パス推奨） */
  path: string
  /** 文字コード */
  encoding?: string
}

/**
 * 統合オプション
 */
export interface SectionMergerOptions {
  /** 欠損セクションを空で埋めるか */
  fill_missing: boolean
  /** 連番のキー接頭辞 (例: "p") */
  key_prefix?: string
}

/**
 * セクション統合リクエスト
 */
export interface SectionMergerRequest {
  sources: SectionMergerSource[]
  extractor: SectionExtractorConfig
  options?: Partial<SectionMergerOptions>
}

/**
 * セクション要素
 */
export interface Section {
  key: string
  source_name: string
  content: string
}

/**
 * キー単位の生成ファイル
 */
export interface SectionMergeFile {
  key: string
  file_name: string
  content: string
}

/**
 * 欠損セクション情報
 */
export interface MissingEntry {
  key: string
  source_name: string
}

/**
 * セクション統合結果
 */
export interface SectionMergeResult {
  sections: Section[]
  files: SectionMergeFile[]
  missing_entries: MissingEntry[]
  total_sources: number
  source_counts?: Array<{
    source_name: string
    sections_found: number
  }>
}

/**
 * パイプラインステップ用: 入力ファイル定義
 */
export interface SectionMergeInputFile {
  /** 表示名 */
  label: string
  /** 絶対パス */
  path: string
}

/**
 * パイプラインステップ用: 出力モード
 */
export type SectionMergeOutputMode = 'per_section' | 'single_file'

/**
 * パイプラインステップ用: エクスポート設定
 */
export type SectionMergeExportMode = 'none' | 'per_section' | 'single_file'

export interface SectionMergeExportSettings {
  mode: SectionMergeExportMode
  /** per_section 用: 出力ディレクトリ */
  directory?: string
  /** per_section 用: ファイル名パターン（例: p{key}.txt） */
  file_pattern?: string
  /** single_file 用: ファイルパス */
  single_file_path?: string
}

/**
 * パイプラインステップに保存するパラメータ
 */
export interface SectionMergeStepParams {
  input_files: SectionMergeInputFile[]
  start_tag: string
  end_tag: string
  regex_mode: boolean
  key_prefix?: string
  fill_missing: boolean
  output_mode: SectionMergeOutputMode
  /** 単一出力時のラッパーテンプレート */
  single_file_template?: 'stacked' | 'raw'
  export?: SectionMergeExportSettings
}
