<script setup lang="ts">
/**
 * RegexReplaceMenu - 正規表現置換ワークフローの選択ダイアログ
 *
 * 目的:
 * - パイプラインに「正規表現置換」ステップを追加する際のモード選択を行う
 * - 近い将来予定されているテーブル置換フローの導線を用意する
 */

type RegexMenuAction = 'table-import' | 'table-manual'

defineProps<{
  modelValue: boolean
  sourceLabel?: string
}>()

const emit = defineEmits<{
  (e: 'update:modelValue', value: boolean): void
  (e: 'select', action: RegexMenuAction): void
  (e: 'close'): void
}>()

const actions: Array<{
  icon: string
  title: string
  description: string
  action: RegexMenuAction
}> = [
  {
    icon: 'mdi-table-import',
    title: 'CSV/TSVを読み込む',
    description: 'CSV / TSV からパターン表を取り込み、まとめてステップ化します',
    action: 'table-import',
  },
  {
    icon: 'mdi-table-edit',
    title: '手動でマッピング表を作成',
    description: '画面内のテーブルエディタでパターンを作成し、一括追加します',
    action: 'table-manual',
  },
]

function closeDialog() {
  emit('update:modelValue', false)
  emit('close')
}

function handleSelect(action: RegexMenuAction) {
  emit('select', action)
}
</script>

<template>
  <v-dialog
    :model-value="modelValue"
    max-width="640"
    @update:model-value="(val) => {
      emit('update:modelValue', val)
      if (!val) emit('close')
    }"
    @keydown.esc="closeDialog"
  >
    <v-card>
      <v-card-title class="d-flex align-center justify-space-between">
        <div>
          <div class="text-h6">正規表現置換の追加方法を選択</div>
          <div class="text-caption text-medium-emphasis">
            {{
              sourceLabel
                ? `${sourceLabel} からの呼び出しです`
                : '用途に合わせてモードを選んでください'
            }}
          </div>
        </div>
        <v-btn icon="mdi-close" variant="text" @click="closeDialog" />
      </v-card-title>

      <v-divider />

      <v-card-text>
        <v-list lines="two">
          <v-list-item
            v-for="item in actions"
            :key="item.action"
            class="regex-menu-item"
            @click="handleSelect(item.action)"
          >
            <template #prepend>
              <v-avatar color="primary" size="40">
                <v-icon>{{ item.icon }}</v-icon>
              </v-avatar>
            </template>
            <v-list-item-title class="font-weight-medium d-flex align-center">
              {{ item.title }}
            </v-list-item-title>
            <v-list-item-subtitle>
              {{ item.description }}
            </v-list-item-subtitle>
          </v-list-item>
        </v-list>
      </v-card-text>

      <v-divider />

      <v-card-actions class="justify-end">
        <v-btn variant="text" @click="closeDialog">閉じる</v-btn>
      </v-card-actions>
    </v-card>
  </v-dialog>
</template>

<style scoped>
.regex-menu-item {
  border-radius: 12px;
  transition: background-color 0.2s ease;
}

.regex-menu-item:not(.v-list-item--disabled):hover {
  background-color: rgba(33, 150, 243, 0.1);
}
</style>
