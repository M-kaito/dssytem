import { computed, ref } from 'vue'
import { defineStore } from 'pinia'
import { invoke } from '@tauri-apps/api/core'
import { load } from 'js-yaml'
import { FileAPI } from '@/api/file'
import type { PipelineDocument } from '@/types/pipeline'

export const useProjectStore = defineStore('project-store', () => {
  const projectRoot = ref<string>('')
  const projectYaml = ref<PipelineDocument | null>(null)
  const lastGeneratedYaml = ref<string>('')
  const historySessions = ref<string[]>([])

  const hasProject = computed(() => projectRoot.value.length > 0)

  function setProjectRoot(root: string) {
    projectRoot.value = root
  }

  async function loadProjectYaml(path?: string) {
    if (!projectRoot.value && !path) return
    const targetPath = path ?? `${projectRoot.value}/project.yaml`
    const result = await FileAPI.readFile(targetPath)
    if (result.success) {
      try {
      projectYaml.value = load(result.data.content) as PipelineDocument
      } catch (error) {
        console.error('YAML parse error', error)
      }
    }
  }

  async function saveProjectYaml(content: string) {
    if (!projectRoot.value) {
      throw new Error('プロジェクトルートが未設定です')
    }
    const path = `${projectRoot.value}/project.yaml`
    const result = await FileAPI.writeFile(path, content, { createBackup: true })
    if (!result.success) {
      throw new Error(result.error)
    }
    lastGeneratedYaml.value = content
  }

  async function generateFromHistory(sessionId?: string) {
    if (!projectRoot.value) {
      throw new Error('プロジェクトルートが未設定です')
    }
    const yaml = await invoke<string>('generate_pipeline_yaml', {
      projectRoot: projectRoot.value,
      sessionId: sessionId ?? null,
      dest: null,
    })
    lastGeneratedYaml.value = yaml
    try {
      projectYaml.value = load(yaml) as PipelineDocument
    } catch (error) {
      console.error('YAML parse error', error)
    }
    return yaml
  }

  return {
    projectRoot,
    projectYaml,
    lastGeneratedYaml,
    historySessions,
    hasProject,
    setProjectRoot,
    loadProjectYaml,
    saveProjectYaml,
    generateFromHistory,
  }
})
