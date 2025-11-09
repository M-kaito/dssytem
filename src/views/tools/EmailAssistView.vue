<!--
  EmailAssistView - メール文章作成支援ツール

  機能: テンプレートベースのメール文章作成
  理由: 定型メールの作成を効率化
  設計思想: テンプレート選択 → カスタマイズ → コピーの流れ
-->

<script setup lang="ts">
import { ref } from 'vue'
import { useToolsStore } from '../../stores/tools'

const toolsStore = useToolsStore()

/**
 * 選択されたテンプレートID
 */
const selectedTemplateId = ref<string>('')

/**
 * 生成されたメール内容
 */
const generatedSubject = ref<string>('')
const generatedBody = ref<string>('')

/**
 * テンプレート選択処理
 *
 * 機能: テンプレートを選択して内容を表示
 * 理由: ユーザーが適切なテンプレートを選べるようにする
 */
function selectTemplate(templateId: string) {
  const template = toolsStore.emailTemplates.find((t) => t.id === templateId)
  if (template) {
    selectedTemplateId.value = templateId
    generatedSubject.value = template.subject
    generatedBody.value = template.body
  }
}

/**
 * メール生成処理（仮実装）
 *
 * 機能: 将来的にLLM APIを使用してメール文章を生成
 * 理由: より洗練されたメール文章を作成
 */
function generateEmail() {
  console.log('LLMによるメール生成機能は将来実装予定')
}
</script>

<template>
  <v-container fluid class="tool-container">
    <v-row justify="center" class="mt-8">
      <v-col cols="12" md="10" lg="8">
        <v-card elevation="2" class="glass-card">
          <!-- ツールヘッダー -->
          <v-card-title class="tool-header text-h4 pa-6">
            <div class="icon-wrapper bg-success">
              <v-icon color="success" size="32">mdi-email-edit</v-icon>
            </div>
            <span class="ml-4">メール文章作成支援</span>
          </v-card-title>

          <v-divider class="divider-subtle"></v-divider>

          <v-card-text class="pa-6">
            <!-- テンプレート選択 -->
            <v-select
              v-model="selectedTemplateId"
              :items="toolsStore.emailTemplates"
              item-title="name"
              item-value="id"
              label="テンプレートを選択"
              variant="outlined"
              class="glass-input"
              @update:model-value="selectTemplate"
            ></v-select>

            <v-alert v-if="!selectedTemplateId" type="info" variant="tonal" class="glass-primary mt-4">
              テンプレートを選択してください。将来的にLLMによる文章生成機能も追加予定です。
            </v-alert>

            <!-- 生成されたメール内容 -->
            <div v-if="selectedTemplateId" class="mt-6">
              <v-text-field
                v-model="generatedSubject"
                label="件名"
                variant="outlined"
                class="glass-input mb-4"
              ></v-text-field>

              <v-textarea
                v-model="generatedBody"
                label="本文"
                variant="outlined"
                class="glass-input"
                rows="10"
                auto-grow
              ></v-textarea>
            </div>
          </v-card-text>

          <v-divider class="divider-subtle"></v-divider>

          <v-card-actions class="pa-6">
            <v-btn
              color="info"
              variant="outlined"
              class="hover-lift"
              :disabled="true"
              @click="generateEmail"
            >
              LLMで生成（将来実装）
            </v-btn>
            <v-spacer></v-spacer>
            <v-btn
              color="success"
              class="hover-lift press-effect"
              :disabled="!selectedTemplateId"
            >
              クリップボードにコピー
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

.bg-success {
  background: rgba(76, 175, 80, 0.08);
}

/* ディバイダー */
.divider-subtle {
  opacity: 0.12;
}
</style>
