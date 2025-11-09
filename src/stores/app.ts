/**
 * アプリケーション全体の状態管理
 *
 * 機能: ナビゲーションドロワーの表示状態などグローバルな状態を管理
 * 理由: 複数のコンポーネント間で共有する状態を一元管理
 * 設計思想: Pinia Composition API形式でシンプルに状態を定義
 */

import { ref } from 'vue'
import { defineStore } from 'pinia'
import type { Notification } from '../types/common'

/**
 * アプリケーションストア
 *
 * 機能: アプリ全体の状態とアクションを提供
 * 理由: UIの状態管理と通知システムの統合
 */
export const useAppStore = defineStore('app', () => {
  /**
   * ナビゲーションドロワーの表示状態
   *
   * 機能: サイドバーの開閉を管理
   * 理由: レスポンシブデザインに対応するため
   */
  const drawerOpen = ref(true)

  /**
   * ローディング状態
   *
   * 機能: アプリケーション全体のローディング表示を管理
   * 理由: 非同期処理中のユーザーフィードバック
   */
  const loading = ref(false)

  /**
   * 通知リスト
   *
   * 機能: アプリケーション全体の通知を管理
   * 理由: ユーザーへのフィードバックを統一的に表示
   */
  const notifications = ref<Notification[]>([])

  /**
   * ドロワーの開閉を切り替え
   *
   * 機能: drawerOpenの状態をトグル
   * 理由: ユーザーアクションに応じて表示を変更
   */
  function toggleDrawer() {
    drawerOpen.value = !drawerOpen.value
  }

  /**
   * ローディング状態を設定
   *
   * 機能: loading状態を更新
   * 理由: 非同期処理の開始・終了を表示
   */
  function setLoading(value: boolean) {
    loading.value = value
  }

  /**
   * 通知を追加
   *
   * 機能: 新しい通知をリストに追加し、自動削除を設定
   * 理由: ユーザーへの情報提供とUXの向上
   */
  function addNotification(notification: Omit<Notification, 'id'>) {
    const id = `notif-${Date.now()}-${Math.random()}`
    const newNotification: Notification = {
      id,
      ...notification,
    }

    notifications.value.push(newNotification)

    // 自動削除（duration指定時）
    if (notification.duration) {
      setTimeout(() => {
        removeNotification(id)
      }, notification.duration)
    }
  }

  /**
   * 通知を削除
   *
   * 機能: 指定IDの通知をリストから削除
   * 理由: 通知の手動/自動削除を可能にする
   */
  function removeNotification(id: string) {
    const index = notifications.value.findIndex((n) => n.id === id)
    if (index !== -1) {
      notifications.value.splice(index, 1)
    }
  }

  /**
   * すべての通知をクリア
   *
   * 機能: 通知リストを空にする
   * 理由: 一括削除機能の提供
   */
  function clearNotifications() {
    notifications.value = []
  }

  return {
    // 状態
    drawerOpen,
    loading,
    notifications,

    // アクション
    toggleDrawer,
    setLoading,
    addNotification,
    removeNotification,
    clearNotifications,
  }
})
