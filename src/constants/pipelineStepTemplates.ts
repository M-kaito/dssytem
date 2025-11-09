import type { TransformStep } from '@/types/text-transform'
import { STEP_TYPE_LABELS } from '@/types/text-transform'

type TemplateStepType =
  | TransformStep['type']
  | 'input_collect'
  | 'export_file'
  | 'section_merge'

export type PipelineStepCategory =
  | '正規表現'
  | '文字整形'
  | 'フィルタリング'
  | 'ユーティリティ'
  | 'フォーマット'

export interface PipelineStepTemplate {
  type: TemplateStepType
  label: string
  description: string
  icon: string
  category: PipelineStepCategory
  keywords: string[]
  defaultParams: Record<string, unknown>
  customForm?: 'section_merge'
}

function label(type: TransformStep['type']) {
  return STEP_TYPE_LABELS[type]
}

export const PIPELINE_STEP_TEMPLATES: PipelineStepTemplate[] = [
  {
    type: 'regex_replace',
    label: label('regex_replace'),
    description: '正規表現でマッチした部分をまとめて置換します',
    icon: 'mdi-regex',
    category: '正規表現',
    keywords: ['regex', 'replace', '置換'],
    defaultParams: {
      pattern: '',
      replacement: '',
      case_insensitive: false,
      multiline: false,
    },
  },
  {
    type: 'section_merge',
    label: 'SectionMerger',
    description: '複数ファイルのタグ範囲を抽出してページ単位で統合します',
    icon: 'mdi-view-sequential',
    category: 'ユーティリティ',
    keywords: ['section', 'merge', 'ページ', '統合'],
    defaultParams: {},
    customForm: 'section_merge',
  },
  {
    type: 'case_convert',
    label: label('case_convert'),
    description: 'テキスト全体を大文字・小文字などに統一します',
    icon: 'mdi-format-letter-case',
    category: '文字整形',
    keywords: ['upper', 'lower', 'case'],
    defaultParams: {
      mode: 'upper',
    },
  },
  {
    type: 'trim',
    label: label('trim'),
    description: '前後や各行の余分な空白を削除します',
    icon: 'mdi-content-cut',
    category: '文字整形',
    keywords: ['trim', 'space', 'whitespace'],
    defaultParams: {
      mode: 'both',
    },
  },
  {
    type: 'line_filter',
    label: label('line_filter'),
    description: '条件に一致する行のみを抽出・除外します',
    icon: 'mdi-filter-variant',
    category: 'フィルタリング',
    keywords: ['filter', 'line', '抽出'],
    defaultParams: {
      pattern: '',
      keep_matching: true,
      use_regex: false,
    },
  },
  {
    type: 'remove_empty_lines',
    label: label('remove_empty_lines'),
    description: '空行をまとめて削除します',
    icon: 'mdi-format-text-wrapping-clip',
    category: 'フィルタリング',
    keywords: ['empty', 'line'],
    defaultParams: {},
  },
  {
    type: 'sort_lines',
    label: label('sort_lines'),
    description: '行単位で昇順/降順に並べ替えます',
    icon: 'mdi-sort-alphabetical-variant',
    category: 'ユーティリティ',
    keywords: ['sort', '並べ替え'],
    defaultParams: {
      descending: false,
      case_sensitive: true,
    },
  },
  {
    type: 'remove_duplicate_lines',
    label: label('remove_duplicate_lines'),
    description: '重複行を取り除いてユニークな行のみ残します',
    icon: 'mdi-content-duplicate',
    category: 'フィルタリング',
    keywords: ['duplicate', 'unique'],
    defaultParams: {
      case_sensitive: true,
    },
  },
  {
    type: 'add_line_numbers',
    label: label('add_line_numbers'),
    description: '各行の先頭に行番号を付与します',
    icon: 'mdi-numeric',
    category: 'ユーティリティ',
    keywords: ['line', 'number'],
    defaultParams: {
      start_from: 1,
      format: '{}: ',
    },
  },
  {
    type: 'join',
    label: label('join'),
    description: '複数行を任意の区切りで1行につなげます',
    icon: 'mdi-link-variant',
    category: 'ユーティリティ',
    keywords: ['join', 'merge'],
    defaultParams: {
      separator: '',
    },
  },
  {
    type: 'add_prefix',
    label: label('add_prefix'),
    description: '各行の先頭に文字列を付与します',
    icon: 'mdi-format-letter-matches',
    category: 'フォーマット',
    keywords: ['prefix', 'format'],
    defaultParams: {
      prefix: '',
      skip_empty_lines: false,
    },
  },
  {
    type: 'add_suffix',
    label: label('add_suffix'),
    description: '各行の末尾に文字列を付与します',
    icon: 'mdi-format-letter-ends-with',
    category: 'フォーマット',
    keywords: ['suffix', 'format'],
    defaultParams: {
      suffix: '',
      skip_empty_lines: false,
    },
  },
  {
    type: 'input_collect',
    label: 'インプット定義',
    description: '参照するファイルやアーティファクトをまとめて定義します',
    icon: 'mdi-database-import',
    category: 'ユーティリティ',
    keywords: ['input', 'source', '参照'],
    defaultParams: {},
  },
  {
    type: 'export_file',
    label: 'Export（書き出し）',
    description: '現在のパイプライン結果をファイルに保存します',
    icon: 'mdi-export',
    category: 'ユーティリティ',
    keywords: ['export', 'write', '保存', '出力'],
    defaultParams: {
      path: '',
      ask_path: true,
      create_backup: true,
      encoding: 'utf-8',
      note: '',
    },
  },
]

export const PIPELINE_STEP_TEMPLATE_MAP = PIPELINE_STEP_TEMPLATES.reduce(
  (acc, template) => {
    acc[template.type] = template
    return acc
  },
  {} as Record<TemplateStepType, PipelineStepTemplate>
)
