/**
 * ファイルシステム関連の型定義
 *
 * 機能: ワークスペースのファイルツリー・タブ管理に必要なデータ構造を集約
 * 理由: Tauri経由のファイル操作とUI状態を型で一貫させる
 */

export type FileKind = 'file' | 'dir'

/**
 * ファイルツリーのノード
 * 子要素は遅延ロード対応のため undefined/null を許容する
 */
export interface FileNode {
  id: string
  name: string
  kind: FileKind
  path: string
  children?: FileNode[] | null
  size?: number
  modifiedAt?: string
}

/**
 * ファイルノードの表示メタ情報
 * UI専用の状態は分離して管理
 */
export interface FileTreeMeta {
  isExpanded: boolean
  isLoading: boolean
  matchedBySearch?: boolean
}

/**
 * Monacoタブ（開いているファイル）
 */
export interface OpenedTab {
  id: string
  path: string
  name: string
  language: string
  content: string
  saved: boolean
  encoding?: string
  cursor?: EditorCursor
  modelUri?: string
}

/**
 * エディタカーソル位置
 */
export interface EditorCursor {
  lineNumber: number
  column: number
}

/**
 * 最近開いたファイル履歴
 */
export interface RecentFileEntry {
  path: string
  openedAt: string
}
