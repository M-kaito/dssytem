import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import type { RunnerReport } from '@/types/pipeline'

export interface RunOptions {
  yamlPath?: string
  dryRun?: boolean
}

export function useRunnerBridge() {
  const running = ref(false)
  const lastReport = ref<RunnerReport | null>(null)
  const lastError = ref<string | null>(null)

  async function runPipeline(projectRoot: string, options: RunOptions = {}) {
    if (!projectRoot) {
      throw new Error('プロジェクトルートが未設定です')
    }
    running.value = true
    lastError.value = null
    try {
      const report = await invoke<RunnerReport>('run_project_pipeline', {
        projectRoot,
        yamlPath: options.yamlPath ?? null,
        dryRun: options.dryRun ?? false,
      })
      lastReport.value = report
      return report
    } catch (error) {
      lastError.value = error instanceof Error ? error.message : String(error)
      throw error
    } finally {
      running.value = false
    }
  }

  return {
    running,
    lastReport,
    lastError,
    runPipeline,
  }
}
