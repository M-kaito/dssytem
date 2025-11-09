<script setup lang="ts">
import { computed } from 'vue'
import { storeToRefs } from 'pinia'
import { useSettingsStore, type FontSizePreset } from '../../stores/useSettingsStore'

type FontSizeOption = {
  value: FontSizePreset
  label: string
  description: string
  previewSize: string
  caption: string
}

const settingsStore = useSettingsStore()
const { fontSizePreset, fontSizePx } = storeToRefs(settingsStore)

const fontSizeOptions: FontSizeOption[] = [
  {
    value: 'small',
    label: 'コンパクト',
    caption: '14px',
    description: '一覧性を優先して画面内に多くの情報を表示します。',
    previewSize: '0.92rem',
  },
  {
    value: 'medium',
    label: '標準',
    caption: '16px',
    description: '読みやすさと情報量のバランスが取れた推奨設定です。',
    previewSize: '1rem',
  },
  {
    value: 'large',
    label: 'ゆったり',
    caption: '18px',
    description: '長文を落ち着いて読みたいときに適した大きめの文字です。',
    previewSize: '1.08rem',
  },
]

const selectedFontSize = computed({
  get: () => fontSizePreset.value,
  set: (value: FontSizePreset) => settingsStore.setFontSizePreset(value),
})

const liveFontSizePx = computed(() => fontSizePx.value)
</script>

<template>
  <v-container class="settings-container" fluid>
    <v-row justify="center">
      <v-col cols="12" lg="10" xl="8">
        <section class="page-header">
          <div class="page-meta">
            <span class="page-tag">環境設定</span>
            <h1>アプリ設定</h1>
            <p>
              表示や挙動をまとめて調整できる場所です。まずは読みやすさに直結するフォントサイズから。
            </p>
          </div>
        </section>

        <v-card class="settings-card" elevation="2">
          <div class="settings-card__header">
            <div>
              <p class="eyebrow">Display</p>
              <h2>表示とタイポグラフィ</h2>
              <p class="description">
                端末ごとの距離感や視認性に合わせて文字のスケールを切り替えられます。
              </p>
            </div>
            <v-chip
              color="primary"
              variant="tonal"
              size="small"
              class="current-value-chip"
            >
              現在: {{ liveFontSizePx }}
            </v-chip>
          </div>

          <v-divider class="my-6"></v-divider>

          <section class="setting-block">
            <header>
              <h3>フォントサイズ</h3>
              <p>アプリ全体のベースフォントサイズを切り替えます。リストやフォームにも即時反映されます。</p>
            </header>

            <v-item-group
              v-model="selectedFontSize"
              class="font-size-options"
              mandatory
            >
              <v-row dense>
                <v-col
                  v-for="option in fontSizeOptions"
                  :key="option.value"
                  cols="12"
                  sm="4"
                >
                  <v-item :value="option.value" v-slot="{ isSelected, toggle }">
                    <v-card
                      class="font-size-option"
                      :class="{ 'font-size-option--active': isSelected }"
                      :elevation="isSelected ? 6 : 1"
                      role="button"
                      tabindex="0"
                      @click="toggle"
                      @keyup.enter="toggle"
                    >
                      <div class="font-size-option__meta">
                        <div class="font-size-option__labels">
                          <span class="font-size-option__label">{{ option.label }}</span>
                          <span class="font-size-option__caption">{{ option.caption }}</span>
                        </div>
                        <p>{{ option.description }}</p>
                      </div>
                      <div
                        class="font-size-option__preview"
                        :style="{ fontSize: option.previewSize }"
                      >
                        Aa あア
                      </div>
                      <v-icon
                        class="font-size-option__icon"
                        :color="isSelected ? 'primary' : 'grey'"
                        size="20"
                      >{{ isSelected ? 'mdi-check-circle' : 'mdi-checkbox-blank-circle-outline' }}
                      </v-icon>
                    </v-card>
                  </v-item>
                </v-col>
              </v-row>
            </v-item-group>
          </section>
        </v-card>
      </v-col>
    </v-row>
  </v-container>
</template>

<style scoped lang="css">
.settings-container {
  padding-top: var(--spacing-8);
  padding-bottom: var(--spacing-8);
}

.page-header h1 {
  margin: var(--spacing-2) 0 var(--spacing-1);
  font-size: var(--text-2xl);
  letter-spacing: var(--letter-spacing-tight);
}

.page-header p {
  color: var(--neutral-600);
  margin: 0;
}

.page-tag {
  display: inline-flex;
  align-items: center;
  padding: 0.2rem 0.75rem;
  border-radius: var(--radius-full);
  background: rgba(33, 150, 243, 0.12);
  color: var(--primary-700);
  font-size: var(--text-sm);
}

.settings-card {
  margin-top: var(--spacing-4);
  border-radius: var(--radius-xl);
  border: 1px solid rgba(0, 0, 0, 0.05);
  background: rgba(255, 255, 255, 0.95);
  backdrop-filter: blur(var(--blur-md));
}

.settings-card__header {
  display: flex;
  justify-content: space-between;
  gap: var(--spacing-4);
  padding: var(--spacing-6);
}

.settings-card__header h2 {
  margin: 0.25rem 0 0.5rem;
  font-size: var(--text-xl);
}

.settings-card__header .description {
  margin: 0;
  color: var(--neutral-600);
}

.current-value-chip {
  align-self: flex-start;
}

.setting-block {
  padding: 0 var(--spacing-6) var(--spacing-6);
}

.setting-block header h3 {
  margin: 0 0 0.25rem;
  font-size: var(--text-lg);
}

.setting-block header p {
  margin: 0 0 var(--spacing-4);
  color: var(--neutral-600);
}

.font-size-option {
  position: relative;
  min-height: 180px;
  border-radius: var(--radius-lg);
  padding: var(--spacing-4);
  transition:
    transform var(--duration-quick) var(--ease-standard),
    box-shadow var(--duration-quick) var(--ease-standard),
    border-color var(--duration-quick) var(--ease-standard);
  border: 1px solid rgba(0, 0, 0, 0.06);
  cursor: pointer;
}

.font-size-option:hover {
  transform: translateY(-2px);
  box-shadow: var(--elevation-2);
}

.font-size-option--active {
  border-color: rgba(33, 150, 243, 0.35);
  box-shadow: var(--elevation-3);
}

.font-size-option__meta {
  display: flex;
  flex-direction: column;
  gap: var(--spacing-2);
}

.font-size-option__labels {
  display: flex;
  justify-content: space-between;
  align-items: baseline;
  font-weight: var(--font-weight-medium);
}

.font-size-option__caption {
  font-size: var(--text-sm);
  color: var(--neutral-600);
}

.font-size-option__meta p {
  margin: 0;
  color: var(--neutral-600);
  font-size: var(--text-sm);
}

.font-size-option__preview {
  margin-top: var(--spacing-4);
  display: flex;
  justify-content: center;
  align-items: center;
  font-weight: var(--font-weight-medium);
  letter-spacing: 0.03em;
}

.font-size-option__icon {
  position: absolute;
  top: var(--spacing-3);
  right: var(--spacing-3);
}

@media (max-width: 600px) {
  .settings-card__header,
  .setting-block {
    padding: var(--spacing-4);
  }

  .font-size-option {
    min-height: 140px;
  }
}
</style>
