/**
 * 機能: ファイルI/O APIラッパー
 * 理由: ファイルの読み書きを型安全に実行
 * 設計思想:
 *   - エンコーディング対応（UTF-8, Shift-JIS）
 *   - バックアップ機能
 *   - Result型による統一的なエラーハンドリング
 */

import { invoke } from '@tauri-apps/api/core'
import type { Result } from '@/types/common'
import type {
  ReadFileRequest,
  ReadFileResponse,
  ReadMultipleFilesRequest,
  ReadMultipleFilesResponse,
  WriteFileRequest,
  WriteFileResponse,
} from '@/types/text-transform'

/**
 * ファイルI/O API
 * 理由: Rustバックエンドのファイル操作をフロントエンドから呼び出す
 */
export const FileAPI = {
  /**
   * ファイルを読み込む
   * 機能: 指定されたパスのファイルを読み込み、エンコーディングを自動検出
   *
   * @param path - ファイルパス
   * @param encoding - エンコーディング指定（省略時は自動検出）
   * @returns ファイル内容
   *
   * @example
   * const result = await FileAPI.readFile('/path/to/file.txt')
   * if (result.success) {
   *   console.log(result.data.content)
   * }
   */
  async readFile(
    path: string,
    encoding?: string
  ): Promise<Result<ReadFileResponse, string>> {
    try {
      const request: ReadFileRequest = { path, encoding }
      const response = await invoke<ReadFileResponse>('read_file', { request })
      return { success: true, data: response }
    } catch (error) {
      return { success: false, error: String(error) }
    }
  },

  /**
   * 複数ファイルを一括読み込み
   * 機能: 複数のファイルを同時に読み込む（エラーがあっても続行）
   * 理由: 一部のファイルが読み込めなくても、他のファイルは取得したい
   *
   * @param paths - ファイルパスの配列
   * @returns 成功したファイル一覧とエラー一覧
   *
   * @example
   * const result = await FileAPI.readMultipleFiles([
   *   '/path/to/file1.txt',
   *   '/path/to/file2.txt',
   * ])
   *
   * if (result.success) {
   *   console.log('成功:', result.data.files.length)
   *   console.log('失敗:', result.data.errors.length)
   * }
   */
  async readMultipleFiles(
    paths: string[]
  ): Promise<Result<ReadMultipleFilesResponse, string>> {
    try {
      const request: ReadMultipleFilesRequest = { paths }
      const response = await invoke<ReadMultipleFilesResponse>('read_multiple_files', { request })
      return { success: true, data: response }
    } catch (error) {
      return { success: false, error: String(error) }
    }
  },

  /**
   * ファイルに書き込む
   * 機能: テキストをファイルに保存（オプションでバックアップ作成）
   *
   * @param path - 保存先パス
   * @param content - 保存するテキスト
   * @param options - オプション（createBackup, encoding）
   * @returns 保存結果
   *
   * @example
   * const result = await FileAPI.writeFile(
   *   '/path/to/output.txt',
   *   'Hello, World!',
   *   { createBackup: true, encoding: 'utf-8' }
   * )
   *
   * if (result.success) {
   *   console.log(result.data.message)
   *   if (result.data.backup_path) {
   *     console.log('バックアップ:', result.data.backup_path)
   *   }
   * }
   */
  async writeFile(
    path: string,
    content: string,
    options?: { createBackup?: boolean; encoding?: string }
  ): Promise<Result<WriteFileResponse, string>> {
    try {
      const request: WriteFileRequest = {
        path,
        content,
        create_backup: options?.createBackup ?? true,
        encoding: options?.encoding,
      }
      const response = await invoke<WriteFileResponse>('write_file', { request })
      return { success: true, data: response }
    } catch (error) {
      return { success: false, error: String(error) }
    }
  },

  /**
   * ファイルの存在確認
   * 機能: 指定されたパスにファイルが存在するか確認
   *
   * @param path - 確認するファイルパス
   * @returns ファイルが存在するか
   *
   * @example
   * const result = await FileAPI.fileExists('/path/to/file.txt')
   * if (result.success && result.data) {
   *   console.log('ファイルが存在します')
   * }
   */
  async fileExists(path: string): Promise<Result<boolean, string>> {
    try {
      const exists = await invoke<boolean>('file_exists', { path })
      return { success: true, data: exists }
    } catch (error) {
      return { success: false, error: String(error) }
    }
  },
}
