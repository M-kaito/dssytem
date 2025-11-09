import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import type { RecordedStepPayload } from '@/types/pipeline'

export function useRecorderBridge(projectRoot: () => string) {
  const recording = ref(false)
  const lastError = ref<string | null>(null)

  async function recordStep(editorFile: string, step: RecordedStepPayload) {
    if (!projectRoot()) {
      throw new Error('プロジェクトルートが未設定です')
    }
    recording.value = true
    lastError.value = null
    try {
      await invoke('record_step', {
        projectRoot: projectRoot(),
        editorFile,
        step,
      })
    } catch (error) {
      lastError.value = error instanceof Error ? error.message : String(error)
    } finally {
      recording.value = false
    }
  }

  function recordRegexReplace(editorFile: string, pattern: string, replacement: string, flags = 'g') {
    return recordStep(editorFile, {
      ts: Date.now(),
      type: 'regex_replace',
      params: {
        pattern,
        replacement,
        flags,
      },
    })
  }

  return {
    recording,
    lastError,
    recordStep,
    recordRegexReplace,
  }
}
