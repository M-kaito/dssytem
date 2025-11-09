/**
 * 便利ツール関連の型定義
 *
 * 機能: 各種ツールで使用するデータ構造を定義
 * 理由: 型安全性を確保し、フロントエンドとバックエンドの連携を明確化
 */

/**
 * ファイル名一括変換ツール: ファイル情報
 */
export interface FileInfo {
  /** ファイルのフルパス */
  path: string
  /** 元のファイル名 */
  originalName: string
  /** 新しいファイル名（変換後） */
  newName: string
  /** ファイルサイズ（バイト） */
  size: number
}

/**
 * ファイル名一括変換ツール: リネーム操作の結果
 */
export interface RenameResult {
  /** リネームに成功したファイル */
  succeeded: FileInfo[]
  /** リネームに失敗したファイル */
  failed: Array<{ file: FileInfo; error: string }>
}

/**
 * メール文章作成支援: メールテンプレート
 */
export interface EmailTemplate {
  /** テンプレートID */
  id: string
  /** テンプレート名 */
  name: string
  /** 件名のテンプレート */
  subject: string
  /** 本文のテンプレート */
  body: string
  /** カテゴリ */
  category: 'business' | 'greeting' | 'apology' | 'inquiry' | 'other'
}

/**
 * メール文章作成支援: 生成されたメール
 */
export interface GeneratedEmail {
  /** 件名 */
  subject: string
  /** 本文 */
  body: string
}

/**
 * OCRツール: OCR処理結果
 */
export interface OcrResult {
  /** 抽出されたテキスト */
  text: string
  /** 信頼度スコア（0.0 - 1.0） */
  confidence: number
  /** 処理時間（ミリ秒） */
  processingTime: number
}

/**
 * 校正ツール: 校正指摘事項
 */
export interface ProofreadIssue {
  /** 指摘箇所の開始位置 */
  start: number
  /** 指摘箇所の終了位置 */
  end: number
  /** 指摘の種類 */
  type: 'typo' | 'grammar' | 'style' | 'consistency'
  /** 問題のある箇所のテキスト */
  original: string
  /** 修正候補 */
  suggestions: string[]
  /** 指摘の説明 */
  message: string
}

/**
 * 校正ツール: 校正結果
 */
export interface ProofreadResult {
  /** 指摘事項のリスト */
  issues: ProofreadIssue[]
  /** 元のテキスト */
  originalText: string
}

/**
 * AST解析文字置換ツール: 置換ルール
 */
export interface AstReplaceRule {
  /** ルールID */
  id: string
  /** 検索パターン（正規表現） */
  pattern: string
  /** 置換後の文字列 */
  replacement: string
  /** 対象とするノードタイプ */
  nodeType?: string
  /** ルールの説明 */
  description: string
}

/**
 * AST解析文字置換ツール: 置換結果
 */
export interface AstReplaceResult {
  /** 置換後のコード */
  modifiedCode: string
  /** 置換箇所の数 */
  replacementCount: number
  /** 置換箇所の詳細 */
  replacements: Array<{
    line: number
    column: number
    original: string
    replaced: string
  }>
}
