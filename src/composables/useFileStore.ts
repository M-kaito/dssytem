/**
 * ファイルワークスペース用のPiniaストア
 *
 * 機能: ファイルツリー・タブ・最近開いたファイルなどIDEライクな状態を一元管理
 * 理由: Monacoエディタ/ファイルツリー/パイプライン間で共有する状態が多いため
 */

import { computed, ref } from 'vue'
import { defineStore } from 'pinia'
import { join } from '@tauri-apps/api/path'
import { FileAPI } from '@/api/file'
import { useAppStore } from '@/stores/app'
import { useFileSystem } from './useFileSystem'
import type {
  EditorCursor,
  FileNode,
  FileTreeMeta,
  OpenedTab,
  RecentFileEntry,
} from '@/types/file'

const MAX_RECENT = 12

/**
 * ファイル種別ごとのデフォルト言語判定
 */
function detectLanguageFromPath(path: string): string {
  const ext = path.split('.').pop()?.toLowerCase()
  switch (ext) {
    case 'ts':
    case 'tsx':
      return 'typescript'
    case 'js':
    case 'jsx':
      return 'javascript'
    case 'rs':
      return 'rust'
    case 'json':
      return 'json'
    case 'vue':
      return 'vue'
    case 'html':
      return 'html'
    case 'css':
    case 'scss':
    case 'sass':
      return 'css'
    case 'md':
      return 'markdown'
    case 'toml':
      return 'toml'
    case 'yaml':
    case 'yml':
      return 'yaml'
    default:
      return 'plaintext'
  }
}

export const useFileStore = defineStore('workspace-file-store', () => {
  const appStore = useAppStore()
  const fileSystem = useFileSystem()

  const rootPath = ref<string>('')
  const rootNode = ref<FileNode | null>(null)
  const treeMeta = ref<Record<string, FileTreeMeta>>({})
  const searchTerm = ref('')
  const loadingTree = ref(false)

  const selectedNodeId = ref<string | null>(null)
  const expandedNodeIds = ref<Set<string>>(new Set())

  const openedTabs = ref<OpenedTab[]>([])
  const activeTabId = ref<string | null>(null)
  const recentFiles = ref<RecentFileEntry[]>([])

  const activeTab = computed(
    () => openedTabs.value.find((tab) => tab.id === activeTabId.value) ?? null
  )
  const unsavedTabs = computed(() => openedTabs.value.filter((tab) => !tab.saved))
  const hasUnsaved = computed(() => unsavedTabs.value.length > 0)

  const nodeIndex = computed<Record<string, FileNode>>(() => {
    const map: Record<string, FileNode> = {}
    const traverse = (node?: FileNode | null) => {
      if (!node) return
      map[node.id] = node
      if (node.children && node.children.length > 0) {
        node.children.forEach((child) => traverse(child))
      }
    }
    traverse(rootNode.value)
    return map
  })

  const treeChildren = computed<FileNode[]>(() => rootNode.value?.children ?? [])

  function updateMeta(node: FileNode, partial?: Partial<FileTreeMeta>) {
    const current = treeMeta.value[node.id] ?? { isExpanded: false, isLoading: false }
    treeMeta.value[node.id] = { ...current, ...partial }
  }

  function applyMetaRecursive(node?: FileNode | null) {
    if (!node) return
    updateMeta(node)
    node.children?.forEach((child) => applyMetaRecursive(child))
  }

  function findNodeById(targetId: string, node: FileNode | null = rootNode.value): FileNode | null {
    if (!node) return null
    if (node.id === targetId) return node
    if (node.children) {
      for (const child of node.children) {
        const found = findNodeById(targetId, child)
        if (found) return found
      }
    }
    return null
  }

  function setRootPath(path: string) {
    rootPath.value = path
  }

  async function loadRoot(path?: string) {
    if (path) {
      setRootPath(path)
    }
    if (!rootPath.value) return

    loadingTree.value = true
    const result = await fileSystem.readDirectoryTree(rootPath.value, { depth: 1 })

    if (result.success) {
      rootNode.value = result.data
      applyMetaRecursive(result.data)
      expandedNodeIds.value = new Set([result.data.id])
    } else {
      appStore.addNotification({
        type: 'error',
        message: `ディレクトリの読み込みに失敗しました: ${result.error}`,
        duration: 4000,
      })
    }
    loadingTree.value = false
  }

  async function refreshTree(targetPath?: string) {
    if (!rootPath.value) return
    await loadRoot(rootPath.value)
    if (targetPath) {
      expandedNodeIds.value.add(targetPath)
    }
  }

  function setSearch(value: string) {
    searchTerm.value = value
  }

  async function ensureChildrenLoaded(nodeId: string) {
    const node = findNodeById(nodeId)
    if (!node || node.kind !== 'dir') return
    if (node.children !== null && node.children !== undefined) {
      return
    }

    updateMeta(node, { isLoading: true })
    const result = await fileSystem.readDirectoryChildren(node.path)
    updateMeta(node, { isLoading: false })

    if (!result.success) {
      appStore.addNotification({
        type: 'error',
        message: `ディレクトリ読み込みに失敗しました: ${result.error}`,
        duration: 4000,
      })
      return
    }

    node.children = result.data
    node.children?.forEach((child) => applyMetaRecursive(child))
  }

  function toggleNode(nodeId: string) {
    const next = new Set(expandedNodeIds.value)
    if (next.has(nodeId)) {
      next.delete(nodeId)
    } else {
      next.add(nodeId)
    }
    expandedNodeIds.value = next
  }

  function selectNode(nodeId: string | null) {
    selectedNodeId.value = nodeId
  }

  function touchRecent(path: string) {
    const existingIndex = recentFiles.value.findIndex((entry) => entry.path === path)
    if (existingIndex !== -1) {
      recentFiles.value.splice(existingIndex, 1)
    }
    recentFiles.value.unshift({
      path,
      openedAt: new Date().toISOString(),
    })
    if (recentFiles.value.length > MAX_RECENT) {
      recentFiles.value.length = MAX_RECENT
    }
  }

  function setActiveTab(tabId: string | null) {
    activeTabId.value = tabId
  }

  function createTab(path: string, content: string): OpenedTab {
    const name = path.split(/[\\/]/).pop() ?? path
    const tab: OpenedTab = {
      id: `tab_${Date.now()}_${Math.random().toString(36).slice(2)}`,
      path,
      name,
      language: detectLanguageFromPath(path),
      content,
      saved: true,
    }
    openedTabs.value.push(tab)
    return tab
  }

  async function openFile(path: string): Promise<OpenedTab | null> {
    const existing = openedTabs.value.find((tab) => tab.path === path)
    if (existing) {
      setActiveTab(existing.id)
      selectNode(existing.path)
      return existing
    }

    const result = await FileAPI.readFile(path)
    if (!result.success) {
      appStore.addNotification({
        type: 'error',
        message: `ファイル読み込みに失敗しました: ${result.error}`,
        duration: 4000,
      })
      return null
    }

    const tab = createTab(path, result.data.content)
    setActiveTab(tab.id)
    selectNode(tab.path)
    touchRecent(path)
    return tab
  }

  async function openNode(nodeId: string): Promise<OpenedTab | null> {
    const node = nodeIndex.value[nodeId]
    if (!node || node.kind !== 'file') return null
    return openFile(node.path)
  }

  function updateTabContent(tabId: string, content: string) {
    const tab = openedTabs.value.find((t) => t.id === tabId)
    if (!tab) return
    tab.content = content
    tab.saved = false
  }

  function updateActiveContent(content: string) {
    if (!activeTabId.value) return
    updateTabContent(activeTabId.value, content)
  }

  function updateCursor(tabId: string, cursor: EditorCursor) {
    const tab = openedTabs.value.find((t) => t.id === tabId)
    if (tab) {
      tab.cursor = cursor
    }
  }

  async function saveTab(tabId: string): Promise<boolean> {
    const tab = openedTabs.value.find((t) => t.id === tabId)
    if (!tab) return false

    const result = await FileAPI.writeFile(tab.path, tab.content, { createBackup: true })
    if (!result.success) {
      appStore.addNotification({
        type: 'error',
        message: `保存に失敗しました: ${result.error}`,
        duration: 4000,
      })
      return false
    }

    tab.saved = true
    touchRecent(tab.path)
    appStore.addNotification({
      type: 'success',
      message: `${tab.name} を保存しました`,
      duration: 2000,
    })
    return true
  }

  async function saveActiveTab(): Promise<boolean> {
    if (!activeTabId.value) return false
    return saveTab(activeTabId.value)
  }

  function closeTab(tabId: string) {
    const index = openedTabs.value.findIndex((tab) => tab.id === tabId)
    if (index === -1) return
    openedTabs.value.splice(index, 1)

    if (activeTabId.value === tabId) {
      const next = openedTabs.value[index] ?? openedTabs.value[index - 1] ?? null
      setActiveTab(next?.id ?? null)
    }
  }

  async function createChildFile(parentPath: string, name: string) {
    const targetPath = await join(parentPath, name)
    const result = await fileSystem.createFile(targetPath)
    if (!result.success) {
      appStore.addNotification({
        type: 'error',
        message: `ファイル作成に失敗しました: ${result.error}`,
        duration: 3000,
      })
      return
    }
    await refreshTree(parentPath)
    appStore.addNotification({
      type: 'success',
      message: `${name} を作成しました`,
      duration: 2000,
    })
  }

  async function createChildDirectory(parentPath: string, name: string) {
    const targetPath = await join(parentPath, name)
    const result = await fileSystem.createDirectory(targetPath)
    if (!result.success) {
      appStore.addNotification({
        type: 'error',
        message: `ディレクトリ作成に失敗しました: ${result.error}`,
        duration: 3000,
      })
      return
    }
    await refreshTree(parentPath)
    appStore.addNotification({
      type: 'success',
      message: `${name} を作成しました`,
      duration: 2000,
    })
  }

  async function deletePath(path: string) {
    const result = await fileSystem.deleteEntry(path)
    if (!result.success) {
      appStore.addNotification({
        type: 'error',
        message: `削除に失敗しました: ${result.error}`,
        duration: 3000,
      })
      return
    }
    if (selectedNodeId.value === path) {
      selectNode(null)
    }
    const tab = openedTabs.value.find((t) => t.path === path)
    if (tab) {
      closeTab(tab.id)
    }
    await refreshTree()
    appStore.addNotification({
      type: 'info',
      message: '削除が完了しました',
      duration: 2000,
    })
  }

  async function renamePath(sourcePath: string, targetPath: string) {
    const result = await fileSystem.renameEntry(sourcePath, targetPath)
    if (!result.success) {
      appStore.addNotification({
        type: 'error',
        message: `リネームに失敗しました: ${result.error}`,
        duration: 3000,
      })
      return
    }

    openedTabs.value.forEach((tab) => {
      if (tab.path === sourcePath) {
        tab.path = targetPath
        tab.name = targetPath.split(/[\\/]/).pop() ?? targetPath
      }
    })

    await refreshTree()

    appStore.addNotification({
      type: 'success',
      message: 'リネームが完了しました',
      duration: 2000,
    })
  }

  async function createProjectRoot(path: string) {
    const result = await fileSystem.createDirectory(path)
    if (!result.success) {
      appStore.addNotification({
        type: 'error',
        message: `プロジェクト作成に失敗しました: ${result.error}`,
        duration: 3000,
      })
      return
    }
    await loadRoot(path)
    appStore.addNotification({
      type: 'success',
      message: '新しいプロジェクトを作成しました',
      duration: 2000,
    })
  }

  function reset() {
    rootNode.value = null
    openedTabs.value = []
    activeTabId.value = null
    selectedNodeId.value = null
    expandedNodeIds.value = new Set()
    treeMeta.value = {}
    recentFiles.value = []
    searchTerm.value = ''
  }

  return {
    rootPath,
    rootNode,
    treeChildren,
    treeMeta,
    searchTerm,
    loadingTree,
    selectedNodeId,
    expandedNodeIds,
    openedTabs,
    activeTabId,
    activeTab,
    unsavedTabs,
    hasUnsaved,
    recentFiles,
    nodeIndex,

    setRootPath,
    loadRoot,
    refreshTree,
    setSearch,
    ensureChildrenLoaded,
    toggleNode,
    selectNode,
    openNode,
    openFile,
    updateTabContent,
    updateActiveContent,
    updateCursor,
    saveActiveTab,
    saveTab,
    closeTab,
    createChildFile,
    createChildDirectory,
    deletePath,
    renamePath,
    createProjectRoot,
    touchRecent,
    setActiveTab,
    reset,
  }
})
