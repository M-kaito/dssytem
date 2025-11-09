<!--
  TextReplaceView - AST解析文字置換ツール

  機能: コードのAST解析による構造的な文字列置換
  理由: 正確で安全なコード変換
  設計思想: コード入力 → ルール設定 → プレビュー → 実行
-->

<script setup lang="ts">
import { ref } from 'vue'

/**
 * 入力コード
 */
const inputCode = ref<string>('')

/**
 * 置換後のコード（プレビュー）
 */
const outputCode = ref<string>('')

/**
 * 処理中フラグ
 */
const processing = ref<boolean>(false)

/**
 * AST解析実行処理（仮実装）
 *
 * 機能: 将来的にRust側でtree-sitterを使用してAST解析
 * 理由: コードの構造を理解した上で置換
 */
function executeReplace() {
  console.log('AST解析文字置換機能は次のフェーズで実装予定')
}
</script>

<template>
  <v-container fluid class="tool-container">
    <v-row justify="center" class="mt-8">
      <v-col cols="12" md="10" lg="8">
        <v-card elevation="2" class="glass-card">
          <!-- ツールヘッダー -->
          <v-card-title class="tool-header text-h4 pa-6">
            <div class="icon-wrapper bg-error">
              <v-icon color="error" size="32">mdi-code-tags</v-icon>
            </div>
            <span class="ml-4">AST解析文字置換</span>
          </v-card-title>

          <v-divider class="divider-subtle"></v-divider>

          <v-card-text class="pa-6">
            <v-alert type="info" variant="tonal" class="glass-primary mb-6">
              このツールは次のフェーズで実装予定です。<br />
              コードのAST（抽象構文木）を解析して、構造的に文字列を置換できるようになります。
            </v-alert>

            <!-- コード入力エリア -->
            <v-textarea
              v-model="inputCode"
              label="対象のコードを入力"
              variant="outlined"
              class="glass-input code-input"
              rows="10"
              auto-grow
              placeholder="// ここにコードを入力してください"
            ></v-textarea>

            <!-- 置換結果プレビュー（将来実装） -->
            <v-textarea
              v-if="outputCode"
              v-model="outputCode"
              label="置換後のコード（プレビュー）"
              variant="outlined"
              class="glass-input code-output mt-6"
              rows="10"
              readonly
            ></v-textarea>
          </v-card-text>

          <v-divider class="divider-subtle"></v-divider>

          <v-card-actions class="pa-6">
            <v-btn
              color="info"
              variant="outlined"
              class="hover-lift"
            >
              ルール管理（将来実装）
            </v-btn>
            <v-spacer></v-spacer>
            <v-btn
              color="error"
              size="large"
              class="hover-lift press-effect"
              :disabled="!inputCode"
              :loading="processing"
              @click="executeReplace"
            >
              置換実行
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

.bg-error {
  background: rgba(229, 57, 53, 0.08);
}

/* ディバイダー */
.divider-subtle {
  opacity: 0.12;
}

/**
 * コード入力エリアのフォント
 *
 * 機能: モノスペースフォントで表示
 * 理由: コードを見やすくする
 */
.code-input :deep(textarea),
.code-output :deep(textarea) {
  font-family: 'Courier New', Courier, monospace !important;
}
</style>
