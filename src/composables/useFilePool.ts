/**
 * 機能: ファイルプール管理のComposable
 * 理由: ファイルプール状態の一元管理
 * 設計思想:
 *   - リアクティブな状態管理
 *   - ファイルの追加・更新・削除
 *   - パイプライン実行結果からの自動更新
 */

import { ref, computed } from 'vue'
import type { FilePool, FileEntry, FileDisplayMetadata, FileDisplayState } from '@/types/file-pool'

/**
 * ファイルプール管理Composable
 * 理由: ファイル群の状態管理とアクセスを提供
 *
 * @returns ファイルプール管理に必要な状態とアクション
 *
 * @example
 * const {
 *   filePool,
 *   selectedFileId,
 *   selectedFile,
 *   addFile,
 *   updateFileContent,
 *   loadFromPipelineResult,
 * } = useFilePool()
 *
 * // ファイル追加
 * addFile({
 *   id: 'file1',
 *   name: 'test.txt',
 *   content: 'Hello',
 *   source: { type: 'loaded', path: '/path/to/test.txt' },
 *   created_at: new Date().toISOString(),
 * })
 */
export function useFilePool() {
  /**
   * 状態
   */
  const filePool = ref<FilePool>({
    files: {},
  })

  const selectedFileId = ref<string | null>(null)

  /**
   * 新規: ファイル表示メタデータ
   * 理由: ファイルの表示状態（初期/生成済み/予定）を管理
   */
  const fileDisplayMetadata = ref<Map<string, FileDisplayMetadata>>(new Map())

  /**
   * 計算プロパティ
   */

  // 選択中のファイル
  const selectedFile = computed<FileEntry | null>(() => {
    if (!selectedFileId.value) return null
    return filePool.value.files[selectedFileId.value] || null
  })

  /**
   * 新規: ファイルを状態別に分類
   * 理由: UIで状態ごとにファイルを表示するため
   */
  const filesByState = computed(() => {
    const result: Record<FileDisplayState, FileEntry[]> = {
      initial: [],
      generated: [],
      pending: [],
      modified: [],
      deleted: [],
    }

    for (const file of Object.values(filePool.value.files)) {
      const metadata = fileDisplayMetadata.value.get(file.id)
      const state = metadata?.state || (file.source.type === 'loaded' ? 'initial' : 'generated')
      result[state].push(file)
    }

    return result
  })

  // 初期ファイル（ユーザーが読み込んだファイル）
  const initialFiles = computed<FileEntry[]>(() => {
    return Object.values(filePool.value.files).filter(
      (f: FileEntry) => f.source.type === 'loaded'
    )
  })

  // 生成ファイル（パイプラインで生成されたファイル）
  const generatedFiles = computed<FileEntry[]>(() => {
    return Object.values(filePool.value.files).filter(
      (f: FileEntry) => f.source.type === 'generated'
    )
  })

  // すべてのファイルID配列
  const allFileIds = computed<string[]>(() => {
    return Object.keys(filePool.value.files)
  })

  // すべてのファイル配列
  const allFiles = computed<FileEntry[]>(() => {
    return Object.values(filePool.value.files)
  })

  // ファイル数
  const fileCount = computed<number>(() => {
    return allFileIds.value.length
  })

  /**
   * アクション
   */

  /**
   * ファイルを追加
   *
   * @param file - 追加するファイルエントリ
   */
  function addFile(file: FileEntry): void {
    filePool.value.files[file.id] = file
  }

  /**
   * ファイル内容を更新
   *
   * @param fileId - 更新するファイルID
   * @param content - 新しい内容
   */
  function updateFileContent(fileId: string, content: string): void {
    const file = filePool.value.files[fileId]
    if (file) {
      filePool.value.files[fileId] = {
        ...file,
        content,
      }
    }
  }

  /**
   * ファイルを削除
   *
   * @param fileId - 削除するファイルID
   */
  function removeFile(fileId: string): void {
    delete filePool.value.files[fileId]

    // 選択中のファイルが削除された場合はクリア
    if (selectedFileId.value === fileId) {
      selectedFileId.value = null
    }
  }

  /**
   * すべてのファイルをクリア
   */
  function clearAll(): void {
    filePool.value.files = {}
    selectedFileId.value = null
  }

  /**
   * パイプライン実行結果からファイルプールを更新
   *
   * @param newPool - 新しいファイルプール
   */
  function loadFromPipelineResult(newPool: FilePool): void {
    filePool.value = newPool

    // 選択中のファイルが削除されている場合はクリア
    if (selectedFileId.value && !filePool.value.files[selectedFileId.value]) {
      selectedFileId.value = null
    }
  }

  /**
   * ファイルパスからファイルを読み込んでプールに追加
   *
   * @param path - ファイルパス
   * @param content - ファイル内容
   * @returns 生成されたファイルID
   */
  function addFileFromPath(path: string, content: string): string {
    // ファイル名を抽出
    const name = path.split('/').pop() || path.split('\\').pop() || 'unknown'

    // 既存のファイル数から新しいIDを生成
    const existingFileCount = Object.keys(filePool.value.files).length
    const fileId = `file${existingFileCount + 1}`

    const file: FileEntry = {
      id: fileId,
      name,
      content,
      source: { type: 'loaded', path },
      created_at: new Date().toISOString(),
    }

    addFile(file)
    return fileId
  }

  /**
   * ファイルIDでファイルを取得
   *
   * @param fileId - ファイルID
   * @returns ファイルエントリまたはundefined
   */
  function getFile(fileId: string): FileEntry | undefined {
    return filePool.value.files[fileId]
  }

  /**
   * ファイルが存在するか確認
   *
   * @param fileId - ファイルID
   * @returns 存在する場合true
   */
  function hasFile(fileId: string): boolean {
    return fileId in filePool.value.files
  }

  /**
   * 選択中のファイルを変更
   *
   * @param fileId - 選択するファイルID
   */
  function selectFile(fileId: string | null): void {
    selectedFileId.value = fileId
  }

  /**
   * 新規: ファイル表示メタデータを更新
   * 機能: ファイルの表示状態を設定
   * 理由: UIでファイルの状態を視覚的に区別するため
   *
   * @param fileId - ファイルID
   * @param metadata - メタデータ（部分更新可能）
   */
  function updateFileMetadata(
    fileId: string,
    metadata: Partial<FileDisplayMetadata>
  ): void {
    const current = fileDisplayMetadata.value.get(fileId) || {
      fileId,
      state: 'initial',
    }

    fileDisplayMetadata.value.set(fileId, { ...current, ...metadata })
  }

  /**
   * 新規: ファイル表示メタデータをクリア
   * 機能: すべてのメタデータを削除
   * 理由: リセット時やファイルプール変更時に使用
   */
  function clearFileMetadata(): void {
    fileDisplayMetadata.value.clear()
  }

  return {
    // 状態
    filePool,
    selectedFileId,
    // 新規状態
    fileDisplayMetadata,
    // 計算プロパティ
    selectedFile,
    initialFiles,
    generatedFiles,
    allFileIds,
    allFiles,
    fileCount,
    // 新規計算プロパティ
    filesByState,
    // アクション
    addFile,
    updateFileContent,
    removeFile,
    clearAll,
    loadFromPipelineResult,
    addFileFromPath,
    getFile,
    hasFile,
    selectFile,
    // 新規アクション
    updateFileMetadata,
    clearFileMetadata,
  }
}
