/**
 * Vue Router設定
 *
 * 機能: SPAのルーティング設定
 * 理由: ページ間のナビゲーションを管理
 * 設計思想: 各機能モジュールを独立したルートとして定義し、拡張性を確保
 */

import { createRouter, createWebHistory } from 'vue-router'
import type { RouteRecordRaw } from 'vue-router'

/**
 * ルート定義
 *
 * 機能: アプリケーションの全ルートを定義
 * 理由: 各ページへのアクセスパスを明確化
 */
const routes: RouteRecordRaw[] = [
  {
    path: '/',
    name: 'home',
    component: () => import('../views/HomeView.vue'),
    meta: {
      title: 'ホーム',
      icon: 'mdi-home',
    },
  },
  {
    path: '/settings',
    name: 'settings',
    component: () => import('../views/settings/AppSettingsView.vue'),
    meta: {
      title: 'アプリ設定',
      icon: 'mdi-cog',
    },
  },
  {
    path: '/tools/file-rename',
    name: 'tools-file-rename',
    component: () => import('../views/tools/FileRenameView.vue'),
    meta: {
      title: 'ファイル名一括変換',
      icon: 'mdi-file-replace',
    },
  },
  {
    path: '/tools/email-assist',
    name: 'tools-email-assist',
    component: () => import('../views/tools/EmailAssistView.vue'),
    meta: {
      title: 'メール文章作成支援',
      icon: 'mdi-email-edit',
    },
  },
  {
    path: '/tools/ocr',
    name: 'tools-ocr',
    component: () => import('../views/tools/OcrView.vue'),
    meta: {
      title: 'OCR',
      icon: 'mdi-text-recognition',
    },
  },
  {
    path: '/tools/proofread',
    name: 'tools-proofread',
    component: () => import('../views/tools/ProofreadView.vue'),
    meta: {
      title: '校正',
      icon: 'mdi-spellcheck',
    },
  },
  {
    path: '/tools/text-replace',
    name: 'tools-text-replace',
    component: () => import('../views/tools/TextReplaceView.vue'),
    meta: {
      title: 'AST解析文字置換',
      icon: 'mdi-code-tags',
    },
  },
  {
    path: '/tools/text-transform',
    name: 'tools-text-transform',
    component: () => import('../views/tools/TextTransformView.vue'),
    meta: {
      title: 'テキスト変換パイプライン',
      icon: 'mdi-pipeline',
    },
  },
  {
    path: '/tools/file-pool-pipeline',
    name: 'tools-file-pool-pipeline',
    component: () => import('../views/tools/FilePoolPipelineView.vue'),
    meta: {
      title: 'ファイルプールパイプライン',
      icon: 'mdi-file-multiple',
    },
  },
]

/**
 * Routerインスタンスの作成
 *
 * 機能: Vue Routerを初期化
 * 理由: HTML5 History APIを使用したSPAルーティング
 */
const router = createRouter({
  history: createWebHistory(),
  routes,
})

/**
 * ナビゲーションガード
 *
 * 機能: ルート遷移時の処理
 * 理由: ページタイトルの動的更新
 */
router.beforeEach((to, _from, next) => {
  // ページタイトルを設定
  const title = to.meta.title as string
  if (title) {
    document.title = `${title} - D-Creates System`
  } else {
    document.title = 'D-Creates System'
  }

  next()
})

export default router
