<!--
  AppLayout - メインレイアウトラッパー

  機能: アプリケーション全体のレイアウト構造を定義
  理由: 共通レイアウト（ヘッダー、サイドバー、メインコンテンツ）の統一
  設計思想: Vuetifyのv-appを使用した標準的なレイアウト構造
-->

<script setup lang="ts">
import { watchEffect } from 'vue'
import { storeToRefs } from 'pinia'
import AppBar from './AppBar.vue'
import NavigationDrawer from './NavigationDrawer.vue'
import { useSettingsStore } from '../../stores/useSettingsStore'

const settingsStore = useSettingsStore()
const { fontSizePx } = storeToRefs(settingsStore)

const applyFontSize = (value: string) => {
  if (typeof document === 'undefined') {
    return
  }
  document.documentElement.style.setProperty('--app-font-size-base', value)
}

watchEffect(() => {
  applyFontSize(fontSizePx.value)
})
</script>

<template>
  <v-app>
    <!-- アプリケーションバー -->
    <AppBar />

    <!-- ナビゲーションドロワー -->
    <NavigationDrawer />

    <!-- メインコンテンツエリア -->
    <v-main>
      <!-- ルーターによって表示されるページコンテンツ -->
      <router-view />
    </v-main>
  </v-app>
</template>

<style scoped lang="css">
/* 将来的にカスタムスタイルが必要な場合はここに記述 */
</style>
