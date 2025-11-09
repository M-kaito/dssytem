import { computed, ref } from 'vue'
import { defineStore } from 'pinia'

export type ThemeMode = 'light' | 'dark'
export type FontSizePreset = 'small' | 'medium' | 'large'

export const useSettingsStore = defineStore('settings-store', () => {
  const theme = ref<ThemeMode>('dark')
  const runnerTimeout = ref<number>(60_000)
  const runnerMemoryLimit = ref<number>(512) // MB
  const fontSizePreset = ref<FontSizePreset>('medium')

  const fontSizePx = computed(() => {
    const presetMap: Record<FontSizePreset, string> = {
      small: '14px',
      medium: '16px',
      large: '18px',
    }
    return presetMap[fontSizePreset.value]
  })

  function setTheme(next: ThemeMode) {
    theme.value = next
  }

  function setRunnerTimeout(value: number) {
    runnerTimeout.value = value
  }

  function setRunnerMemoryLimit(value: number) {
    runnerMemoryLimit.value = value
  }

  function setFontSizePreset(value: FontSizePreset) {
    fontSizePreset.value = value
  }

  return {
    theme,
    runnerTimeout,
    runnerMemoryLimit,
    setTheme,
    setRunnerTimeout,
    setRunnerMemoryLimit,
    fontSizePreset,
    fontSizePx,
    setFontSizePreset,
  }
})
