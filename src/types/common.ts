/**
 * 共通型定義
 *
 * 機能: アプリケーション全体で使用する共通の型定義
 * 理由: 型安全性を確保し、コードの可読性と保守性を向上
 */

/**
 * ナビゲーションメニュー項目の型定義
 *
 * 機能: サイドナビゲーションメニューの項目を表現
 * 理由: ルーティングとUIの一貫性を保つ
 */
export interface MenuItem {
  /** メニュー項目のタイトル */
  title: string
  /** Material Design Iconのアイコン名 */
  icon: string
  /** ルーターのパス */
  path: string
  /** サブメニュー（ネストされたメニュー項目） */
  children?: MenuItem[]
}

/**
 * 通知メッセージの型定義
 *
 * 機能: アプリケーション内の通知を表現
 * 理由: 統一された通知システムの構築
 */
export interface Notification {
  /** 一意のID */
  id: string
  /** 通知のタイプ */
  type: 'success' | 'error' | 'warning' | 'info'
  /** 通知メッセージ */
  message: string
  /** 表示期間（ミリ秒、undefinedの場合は自動で閉じない） */
  duration?: number
}

/**
 * API呼び出し結果の型定義（Result型パターン）
 *
 * 機能: 成功・失敗を明示的に表現
 * 理由: エラーハンドリングを型安全に行う
 */
export type Result<T, E = Error> =
  | { success: true; data: T }
  | { success: false; error: E }
