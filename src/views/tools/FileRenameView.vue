<!--
  FileRenameView - ファイル名一括変換ツール

  機能: 複数ファイルのリネーム処理
  理由: 大量のファイルを効率的にリネーム
  設計思想: ドラッグ&ドロップ + プレビュー + 実行の3ステップUI
-->

<script setup lang="ts">
import { ref } from 'vue'

/**
 * ページの初期化処理
 *
 * 機能: コンポーネントマウント時の初期設定
 * 理由: 将来的にファイル選択やリネーム処理を実装
 */
const files = ref<File[]>([])

/**
 * ファイル選択処理（仮実装）
 *
 * 機能: 将来的にTauri APIでファイル選択ダイアログを開く
 * 理由: ユーザーがファイルを選択できるようにする
 */
function selectFiles() {
  console.log('ファイル選択機能は次のフェーズで実装予定')
}

/**
 * リネーム実行処理（仮実装）
 *
 * 機能: 将来的にRust側でファイルリネーム処理を実行
 * 理由: 選択されたファイルを一括リネーム
 */
function executeRename() {
  console.log('リネーム実行機能は次のフェーズで実装予定')
}
</script>

<template>
  <v-container fluid class="tool-container">
    <v-row justify="center" class="mt-8">
      <v-col cols="12" md="10" lg="8">
        <v-card elevation="2" class="glass-card">
          <!-- ツールヘッダー -->
          <v-card-title class="tool-header text-h4 pa-6">
            <div class="icon-wrapper bg-primary">
              <v-icon color="primary" size="32">mdi-file-replace</v-icon>
            </div>
            <span class="ml-4">ファイル名一括変換</span>
          </v-card-title>

          <v-divider class="divider-subtle"></v-divider>

          <v-card-text class="pa-6">
            <!-- ファイル選択エリア -->
            <v-alert type="info" variant="tonal" class="glass-primary mb-6">
              このツールは次のフェーズで実装予定です。<br />
              ファイルをドラッグ&ドロップまたは選択して、一括リネームを行えるようになります。
            </v-alert>

            <div class="d-flex justify-center mb-6">
              <v-btn
                color="primary"
                size="large"
                prepend-icon="mdi-folder-open"
                class="glass-button hover-lift"
                @click="selectFiles"
              >
                ファイルを選択
              </v-btn>
            </div>

            <!-- 選択されたファイル一覧（将来実装） -->
            <v-card v-if="files.length > 0" class="glass-surface pa-4">
              <v-card-subtitle class="text-neutral-700">選択されたファイル</v-card-subtitle>
              <v-list class="transparent">
                <v-list-item
                  v-for="(file, index) in files"
                  :key="index"
                  :title="file.name"
                  class="list-item-glass"
                ></v-list-item>
              </v-list>
            </v-card>
          </v-card-text>

          <v-divider class="divider-subtle"></v-divider>

          <v-card-actions class="pa-6">
            <v-spacer></v-spacer>
            <v-btn
              color="primary"
              size="large"
              class="hover-lift press-effect"
              :disabled="files.length === 0"
              @click="executeRename"
            >
              リネーム実行
            </v-btn>
          </v-card-actions>
        </v-card>
      </v-col>
    </v-row>
  </v-container>
</template>

<style scoped lang="css">
/**
 * ツールページ共通スタイル - ガラス質感と呼吸感
 *
 * 機能: 透明感のある洗練されたツールUI
 * 理由: 光の階層による立体的な呼吸感の演出
 */

/* コンテナ */
.tool-container {
  padding: var(--spacing-6);
}

/* ツールヘッダー */
.tool-header {
  display: flex;
  align-items: center;
  font-weight: var(--font-weight-medium);
  color: var(--neutral-800);
  letter-spacing: var(--letter-spacing-tight);
}

/* アイコンラッパー */
.icon-wrapper {
  width: 56px;
  height: 56px;
  border-radius: var(--radius-xl);
  display: flex;
  justify-content: center;
  align-items: center;
  background: rgba(33, 150, 243, 0.08);
}

.bg-primary {
  background: rgba(33, 150, 243, 0.08);
}

/* ディバイダー */
.divider-subtle {
  opacity: 0.12;
}

/* リスト項目 */
.list-item-glass {
  border-radius: var(--radius-lg);
  margin-bottom: var(--spacing-1);
  transition: background var(--duration-quick) var(--ease-standard);
}

.list-item-glass:hover {
  background: rgba(0, 0, 0, 0.04);
}

.transparent {
  background: transparent !important;
}

.text-neutral-700 {
  color: var(--neutral-700);
}
</style>
