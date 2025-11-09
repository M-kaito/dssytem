<!--
  NavigationDrawer - ナビゲーションドロワー

  機能: サイドメニューによるページナビゲーション
  理由: 各ツールページへのリンクを提供
  設計思想: ルート定義から動的にメニューを生成
-->

<script setup lang="ts">
import { computed } from 'vue'
import { useRouter } from 'vue-router'
import { useAppStore } from '../../stores/app'

/**
 * ルーターとストアの取得
 *
 * 機能: ルーティング情報とアプリケーション状態にアクセス
 * 理由: 動的なメニュー生成とドロワー制御
 */
const router = useRouter()
const appStore = useAppStore()

/**
 * メニュー項目リストの生成
 *
 * 機能: ルート定義からナビゲーションメニューを動的に生成
 * 理由: ルート追加時に自動でメニューに反映される
 */
const menuItems = computed(() => {
  return router.getRoutes()
    .filter((route) => route.meta?.title) // titleメタを持つルートのみ
    .map((route) => ({
      title: route.meta.title as string,
      icon: route.meta.icon as string,
      path: route.path,
    }))
})

/**
 * ドロワーの開閉状態
 *
 * 機能: Piniaストアと双方向バインディング
 * 理由: 複数コンポーネントで同期した状態を保持
 */
const drawer = computed({
  get: () => appStore.drawerOpen,
  set: (value: boolean) => {
    if (value !== appStore.drawerOpen) {
      appStore.toggleDrawer()
    }
  },
})
</script>

<template>
  <!-- ナビゲーションドロワー（サイドメニュー） - ガラス質感 -->
  <v-navigation-drawer
    v-model="drawer"
    app
    class="glass-navigation"
  >
    <!-- ユーザープロフィール -->
    <v-list class="user-profile-section">
      <v-list-item
        title="ユーザー名"
        subtitle="user@example.com"
        class="user-profile-item"
      >
        <template v-slot:prepend>
          <v-avatar color="primary" class="profile-avatar">
            <v-icon color="white">mdi-account</v-icon>
          </v-avatar>
        </template>
      </v-list-item>
    </v-list>

    <v-divider class="nav-divider"></v-divider>

    <!-- メニュー項目リスト -->
    <v-list density="compact" nav class="nav-menu">
      <v-list-item
        v-for="item in menuItems"
        :key="item.path"
        :prepend-icon="item.icon"
        :title="item.title"
        :to="item.path"
        class="nav-item transition-quick"
      ></v-list-item>
    </v-list>
  </v-navigation-drawer>
</template>

<style scoped lang="css">
/**
 * Navigation Drawerのスタイル - ガラス質感と微細な動き
 *
 * 機能: 透明感のあるサイドメニュー
 * 理由: 光の階層による立体的な呼吸感
 */

/* ガラスナビゲーションの追加スタイル */
.glass-navigation {
  /* Vuetifyのデフォルトスタイルを上書き */
  background: rgba(255, 255, 255, 0.92) !important;
  backdrop-filter: blur(var(--blur-xl)) saturate(200%);
  -webkit-backdrop-filter: blur(var(--blur-xl)) saturate(200%);
}

/* ユーザープロフィールセクション */
.user-profile-section {
  padding-top: var(--spacing-4);
  padding-bottom: var(--spacing-2);
}

.user-profile-item {
  border-radius: var(--radius-lg);
  margin: 0 var(--spacing-2);
}

.profile-avatar {
  transition: transform var(--duration-quick) var(--ease-standard);
}

.user-profile-item:hover .profile-avatar {
  transform: scale(1.05);
}

/* ディバイダー */
.nav-divider {
  opacity: 0.12;
  margin: var(--spacing-2) var(--spacing-4);
}

/* ナビゲーションメニュー */
.nav-menu {
  padding: var(--spacing-2);
}

/* ナビゲーション項目 */
.nav-item {
  margin-bottom: var(--spacing-1);
  border-radius: var(--radius-lg);
}

/* アクティブな項目の強調 */
.nav-item.v-list-item--active {
  background: rgba(33, 150, 243, 0.08) !important;
  border-left: 3px solid var(--primary-500);
}

.nav-item:not(.v-list-item--active):hover {
  background: rgba(0, 0, 0, 0.04);
}
</style>
