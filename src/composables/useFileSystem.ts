/**
 * ファイルシステム操作Composable
 *
 * 機能: Tauriコマンドを使ったファイル/ディレクトリアクセスをVue側に提供
 * 理由: すべてのファイル操作I/Fを一箇所にまとめて扱いやすくする
 */

import { invoke } from '@tauri-apps/api/core'
import type { Result } from '@/types/common'
import type { FileNode } from '@/types/file'

export interface ReadDirectoryOptions {
  depth?: number
}

export function useFileSystem() {
  /**
   * ディレクトリツリーを取得
   */
  async function readDirectoryTree(
    path: string,
    options: ReadDirectoryOptions = {}
  ): Promise<Result<FileNode, string>> {
    try {
      const node = await invoke<FileNode>('read_directory_tree', {
        path,
        depth: options.depth ?? 1,
      })
      return { success: true, data: node }
    } catch (error) {
      return { success: false, error: String(error) }
    }
  }

  /**
   * 子ディレクトリ一覧を取得
   */
  async function readDirectoryChildren(path: string): Promise<Result<FileNode[], string>> {
    try {
      const nodes = await invoke<FileNode[]>('read_directory_children', { path })
      return { success: true, data: nodes }
    } catch (error) {
      return { success: false, error: String(error) }
    }
  }

  /**
   * 新規ファイルを作成
   */
  async function createFile(path: string): Promise<Result<void, string>> {
    try {
      await invoke<void>('create_file_entry', { path })
      return { success: true, data: undefined }
    } catch (error) {
      return { success: false, error: String(error) }
    }
  }

  /**
   * 新規ディレクトリを作成
   */
  async function createDirectory(path: string): Promise<Result<void, string>> {
    try {
      await invoke<void>('create_directory_entry', { path })
      return { success: true, data: undefined }
    } catch (error) {
      return { success: false, error: String(error) }
    }
  }

  /**
   * ファイル/ディレクトリを削除
   */
  async function deleteEntry(path: string): Promise<Result<void, string>> {
    try {
      await invoke<void>('delete_entry', { path })
      return { success: true, data: undefined }
    } catch (error) {
      return { success: false, error: String(error) }
    }
  }

  /**
   * パスをリネーム
   */
  async function renameEntry(
    sourcePath: string,
    targetPath: string
  ): Promise<Result<void, string>> {
    try {
      await invoke<void>('rename_entry', { sourcePath, targetPath })
      return { success: true, data: undefined }
    } catch (error) {
      return { success: false, error: String(error) }
    }
  }

  /**
   * エントリを移動
   */
  async function moveEntry(
    sourcePath: string,
    targetDirectory: string
  ): Promise<Result<void, string>> {
    try {
      await invoke<void>('move_entry', { sourcePath, targetDirectory })
      return { success: true, data: undefined }
    } catch (error) {
      return { success: false, error: String(error) }
    }
  }

  return {
    readDirectoryTree,
    readDirectoryChildren,
    createFile,
    createDirectory,
    deleteEntry,
    renameEntry,
    moveEntry,
  }
}
