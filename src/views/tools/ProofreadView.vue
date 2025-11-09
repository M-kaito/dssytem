<!--
  ProofreadView - 校正ツール

  機能: テキストの誤字脱字チェック
  理由: 文書の品質向上
  設計思想: テキスト入力 → 校正実行 → 指摘事項表示
-->

<script setup lang="ts">
import { ref } from 'vue'

/**
 * 校正対象のテキスト
 */
const inputText = ref<string>('')

/**
 * 校正結果（仮）
 */
const issues = ref<any[]>([])

/**
 * 処理中フラグ
 */
const processing = ref<boolean>(false)

/**
 * 校正実行処理（仮実装）
 *
 * 機能: 将来的にRust側で校正エンジンを実行
 * 理由: 誤字脱字や表記ゆれを検出
 */
function executeProofread() {
  console.log('校正実行機能は次のフェーズで実装予定')
}
</script>

<template>
  <v-container fluid class="tool-container">
    <v-row justify="center" class="mt-8">
      <v-col cols="12" md="10" lg="8">
        <v-card elevation="2" class="glass-card">
          <!-- ツールヘッダー -->
          <v-card-title class="tool-header text-h4 pa-6">
            <div class="icon-wrapper bg-warning">
              <v-icon color="warning" size="32">mdi-spellcheck</v-icon>
            </div>
            <span class="ml-4">校正ツール</span>
          </v-card-title>

          <v-divider class="divider-subtle"></v-divider>

          <v-card-text class="pa-6">
            <v-alert type="info" variant="tonal" class="glass-primary mb-6">
              このツールは次のフェーズで実装予定です。<br />
              テキストを入力して、誤字脱字や表記ゆれをチェックできるようになります。
            </v-alert>

            <!-- テキスト入力エリア -->
            <v-textarea
              v-model="inputText"
              label="校正するテキストを入力"
              variant="outlined"
              class="glass-input"
              rows="10"
              auto-grow
              placeholder="ここにテキストを入力してください"
            ></v-textarea>

            <!-- 校正結果表示（将来実装） -->
            <v-card v-if="issues.length > 0" class="glass-surface mt-6 pa-4">
              <v-card-subtitle class="text-neutral-700">指摘事項</v-card-subtitle>
              <v-list class="transparent">
                <v-list-item
                  v-for="(issue, index) in issues"
                  :key="index"
                  :title="issue.message"
                  class="list-item-glass"
                ></v-list-item>
              </v-list>
            </v-card>
          </v-card-text>

          <v-divider class="divider-subtle"></v-divider>

          <v-card-actions class="pa-6">
            <v-spacer></v-spacer>
            <v-btn
              color="warning"
              size="large"
              class="hover-lift press-effect"
              :disabled="!inputText"
              :loading="processing"
              @click="executeProofread"
            >
              校正実行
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

.bg-warning {
  background: rgba(251, 140, 0, 0.08);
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
