<!--
  AppBar - アプリケーションヘッダー

  機能: アプリケーション全体のトップバー
  理由: ナビゲーションメニューの開閉とアプリケーション名を表示
  設計思想: 現在のApp.vueからヘッダー部分を抽出し、再利用可能に
-->

<script setup lang="ts">
import { useAppStore } from '../../stores/app'

/**
 * アプリケーションストアの使用
 *
 * 機能: ドロワーの開閉状態を管理
 * 理由: 複数コンポーネント間で状態を共有
 */
const appStore = useAppStore()

/**
 * ドロワートグル処理
 *
 * 機能: ナビゲーションドロワーの表示/非表示を切り替え
 * 理由: ユーザーがサイドメニューを開閉できるようにする
 */
function handleToggleDrawer() {
  appStore.toggleDrawer()
}
</script>

<template>
  <!-- アプリケーションバー（ヘッダー） - ガラス質感 -->
  <v-app-bar
    color="surface"
    prominent
    class="glass-header"
  >
    <!-- ハンバーガーメニューアイコン -->
    <v-app-bar-nav-icon
      @click="handleToggleDrawer"
      class="hover-lift"
    ></v-app-bar-nav-icon>

    <!-- アプリケーション名 -->
    <v-toolbar-title class="app-title">
      D-Creates System
    </v-toolbar-title>

    <v-spacer></v-spacer>

    <!-- ヘッダー右側のアクションボタン -->
    <v-btn icon variant="text" class="hover-lift">
      <v-icon>mdi-magnify</v-icon>
    </v-btn>

    <v-btn icon variant="text" class="hover-lift">
      <v-icon>mdi-dots-vertical</v-icon>
    </v-btn>
  </v-app-bar>
</template>

<style scoped lang="css">
/**
 * App Barのスタイル - ガラス質感と微細な動き
 *
 * 機能: 透明感のあるヘッダー
 * 理由: 光の階層による立体的な呼吸感
 */

/* アプリケーションタイトル */
.app-title {
  font-weight: var(--font-weight-medium);
  letter-spacing: var(--letter-spacing-wide);
  color: var(--neutral-800);
}

/* ガラスヘッダーの追加スタイル */
.glass-header {
  /* Vuetifyのデフォルトスタイルを上書き */
  background: rgba(255, 255, 255, 0.88) !important;
  backdrop-filter: blur(var(--blur-lg)) saturate(170%);
  -webkit-backdrop-filter: blur(var(--blur-lg)) saturate(170%);
}
</style>
