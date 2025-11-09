<!--
  App.vue - メインアプリケーションコンポーネント

  機能: レイアウトを適用したルートコンポーネント
  理由: Vue Routerと統合し、SPAとして動作
  設計思想: AppLayoutコンポーネントでレイアウトを一元管理
-->

<script setup lang="ts">
import AppLayout from './components/layout/AppLayout.vue'
</script>

<template>
  <!-- アプリケーションレイアウト -->
  <AppLayout />
</template>

<style scoped lang="css">
/* 必要に応じてグローバルスタイルを追加 */
</style>