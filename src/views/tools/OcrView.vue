<!--
  OcrView - OCRツール

  機能: 画像からテキストを抽出
  理由: スキャン文書や画像のテキスト化
  設計思想: 画像アップロード → OCR処理 → 結果表示
-->

<script setup lang="ts">
import { ref } from 'vue'

/**
 * 選択された画像ファイル
 */
const selectedImage = ref<File | null>(null)

/**
 * OCR処理結果
 */
const ocrText = ref<string>('')

/**
 * 処理中フラグ
 */
const processing = ref<boolean>(false)

/**
 * 画像選択処理
 *
 * 機能: ユーザーが画像ファイルを選択
 * 理由: OCR処理の対象画像を取得
 */
function selectImage() {
  console.log('画像選択機能は次のフェーズで実装予定')
}

/**
 * OCR実行処理（仮実装）
 *
 * 機能: 将来的にRust側でTesseractを使用してOCR処理
 * 理由: 画像からテキストを抽出
 */
function executeOcr() {
  console.log('OCR実行機能は次のフェーズで実装予定')
}
</script>

<template>
  <v-container fluid class="tool-container">
    <v-row justify="center" class="mt-8">
      <v-col cols="12" md="10" lg="8">
        <v-card elevation="2" class="glass-card">
          <!-- ツールヘッダー -->
          <v-card-title class="tool-header text-h4 pa-6">
            <div class="icon-wrapper bg-info">
              <v-icon color="info" size="32">mdi-text-recognition</v-icon>
            </div>
            <span class="ml-4">OCR（文字認識）</span>
          </v-card-title>

          <v-divider class="divider-subtle"></v-divider>

          <v-card-text class="pa-6">
            <v-alert type="info" variant="tonal" class="glass-primary mb-6">
              このツールは次のフェーズで実装予定です。<br />
              画像ファイルをアップロードして、テキストを抽出できるようになります。
            </v-alert>

            <div class="d-flex justify-center mb-6">
              <v-btn
                color="info"
                size="large"
                prepend-icon="mdi-image-plus"
                class="glass-button hover-lift"
                @click="selectImage"
              >
                画像を選択
              </v-btn>
            </div>

            <!-- OCR結果表示 -->
            <v-textarea
              v-if="ocrText"
              v-model="ocrText"
              label="抽出されたテキスト"
              variant="outlined"
              class="glass-input"
              rows="10"
              readonly
            ></v-textarea>
          </v-card-text>

          <v-divider class="divider-subtle"></v-divider>

          <v-card-actions class="pa-6">
            <v-spacer></v-spacer>
            <v-btn
              color="info"
              size="large"
              class="hover-lift press-effect"
              :disabled="!selectedImage"
              :loading="processing"
              @click="executeOcr"
            >
              OCR実行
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
}

.bg-info {
  background: rgba(33, 150, 243, 0.08);
}

/* ディバイダー */
.divider-subtle {
  opacity: 0.12;
}
</style>
