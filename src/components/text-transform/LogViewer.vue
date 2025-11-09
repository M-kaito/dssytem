<!--
  LogViewer - 実行ログビューア

  機能: パイプライン実行時の詳細ログ表示
  理由: 各ステップの成功/失敗を確認
  設計思想:
    - ステップごとの実行結果を視覚的に表示
    - 処理時間の表示
    - エラーメッセージの明示
-->

<script setup lang="ts">
import { computed } from 'vue'
import type { StepLog } from '@/types/text-transform'

/**
 * Props定義
 */
interface Props {
  logs: StepLog[] // ステップ実行ログ
  processingTimeMs: number // 全体の処理時間
}

const props = withDefaults(defineProps<Props>(), {
  logs: () => [],
  processingTimeMs: 0,
})

/**
 * ログがあるかどうか
 */
const hasLogs = computed(() => props.logs.length > 0)

/**
 * 成功したステップ数
 */
const successCount = computed(() => props.logs.filter((log) => log.success).length)

/**
 * 失敗したステップ数
 */
const failureCount = computed(() => props.logs.filter((log) => !log.success).length)

/**
 * すべて成功したかどうか
 */
const allSuccess = computed(() => hasLogs.value && failureCount.value === 0)

/**
 * ログアイテムのアイコン
 *
 * @param log - ステップログ
 * @returns アイコン名
 */
function getLogIcon(log: StepLog): string {
  return log.success ? 'mdi-check-circle' : 'mdi-alert-circle'
}

/**
 * ログアイテムの色
 *
 * @param log - ステップログ
 * @returns 色名
 */
function getLogColor(log: StepLog): string {
  return log.success ? 'success' : 'error'
}

/**
 * 処理時間のフォーマット
 *
 * @param ms - ミリ秒
 * @returns フォーマットされた文字列
 */
function formatTime(ms: number): string {
  return `${ms}ms`
}

/**
 * サマリーカードの色
 */
const summaryColor = computed(() => {
  if (!hasLogs.value) return 'grey'
  return allSuccess.value ? 'success' : 'warning'
})

/**
 * サマリーアイコン
 */
const summaryIcon = computed(() => {
  if (!hasLogs.value) return 'mdi-information'
  return allSuccess.value ? 'mdi-check-circle' : 'mdi-alert'
})
</script>

<template>
  <div class="log-viewer">
    <!-- ログがない場合 -->
    <v-alert v-if="!hasLogs" type="info" variant="tonal" class="glass-primary">
      まだログがありません。プレビューまたは実行を行うとログが表示されます。
    </v-alert>

    <!-- ログがある場合 -->
    <div v-else>
      <!-- サマリーカード -->
      <v-card :color="summaryColor" variant="tonal" class="mb-4">
        <v-card-text class="pa-4">
          <div class="d-flex align-center">
            <v-icon :color="summaryColor" size="32" class="mr-3">
              {{ summaryIcon }}
            </v-icon>
            <div>
              <div class="text-h6 font-weight-medium">
                実行結果サマリー
              </div>
              <div class="text-body-2 mt-1">
                成功: {{ successCount }}ステップ・
                失敗: {{ failureCount }}ステップ・
                処理時間: {{ formatTime(processingTimeMs) }}
              </div>
            </div>
          </div>
        </v-card-text>
      </v-card>

      <!-- ステップログ詳細 -->
      <v-card variant="outlined">
        <v-card-title class="pa-4">
          ステップ詳細ログ
        </v-card-title>

        <v-divider></v-divider>

        <v-list class="pa-0">
          <v-list-item
            v-for="(log, index) in logs"
            :key="index"
            class="log-item"
          >
            <template #prepend>
              <v-avatar :color="getLogColor(log)" size="36">
                <v-icon :color="getLogColor(log)" size="20">
                  {{ getLogIcon(log) }}
                </v-icon>
              </v-avatar>
            </template>

            <v-list-item-title class="font-weight-medium">
              ステップ {{ log.step_number }}: {{ log.step_name }}
            </v-list-item-title>

            <v-list-item-subtitle class="text-caption mt-1">
              {{ formatTime(log.processing_time_ms) }}
            </v-list-item-subtitle>

            <!-- エラーメッセージ -->
            <v-list-item-subtitle
              v-if="!log.success && log.message"
              class="text-error mt-2"
            >
              <v-icon size="16" color="error" class="mr-1">mdi-alert</v-icon>
              {{ log.message }}
            </v-list-item-subtitle>

            <v-divider v-if="index < logs.length - 1" class="mt-3"></v-divider>
          </v-list-item>
        </v-list>
      </v-card>

      <!-- エラーのあるステップのみ表示オプション（将来拡張） -->
      <!-- <v-checkbox
        v-if="failureCount > 0"
        label="エラーのあるステップのみ表示"
        density="compact"
        class="mt-4"
      ></v-checkbox> -->
    </div>
  </div>
</template>

<style scoped lang="css">
/**
 * ログビューアのスタイル
 */
.log-viewer {
  min-height: 300px;
}

/**
 * ログアイテムのスタイル
 */
.log-item {
  padding: 12px 16px;
}

.log-item:hover {
  background-color: rgba(0, 0, 0, 0.02);
}

/**
 * エラーテキスト
 */
.text-error {
  color: rgb(var(--v-theme-error));
}
</style>
