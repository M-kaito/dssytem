/**
 * ツール関連の状態管理
 *
 * 機能: 各種便利ツールの状態を管理
 * 理由: ツール固有のデータと処理結果を保持
 * 設計思想: 各ツールの状態を分離して管理し、拡張性を確保
 */

import { ref } from 'vue'
import { defineStore } from 'pinia'
import type {
  FileInfo,
  EmailTemplate,
  OcrResult,
  ProofreadResult,
  AstReplaceRule,
} from '../types/tools'

/**
 * ツールストア
 *
 * 機能: 便利ツール群の状態とアクションを提供
 * 理由: ツール間のデータ共有と永続化の準備
 */
export const useToolsStore = defineStore('tools', () => {
  /**
   * ファイル名一括変換: 選択されたファイルリスト
   */
  const renameFiles = ref<FileInfo[]>([])

  /**
   * メール文章作成支援: メールテンプレートリスト
   */
  const emailTemplates = ref<EmailTemplate[]>([
    {
      id: 'business-greeting',
      name: 'ビジネス挨拶',
      subject: 'お世話になっております',
      body: 'お世話になっております。\n株式会社◯◯の◯◯です。\n\n',
      category: 'business',
    },
    {
      id: 'meeting-request',
      name: '打ち合わせ依頼',
      subject: '【ご相談】打ち合わせのお願い',
      body: 'お世話になっております。\n\n下記の件につきまして、打ち合わせのお時間をいただけませんでしょうか。\n\n',
      category: 'business',
    },
    {
      id: 'apology',
      name: 'お詫び',
      subject: 'お詫びとご報告',
      body: 'いつもお世話になっております。\n\nこの度は、大変申し訳ございませんでした。\n\n',
      category: 'apology',
    },
  ])

  /**
   * OCR: 最新の処理結果
   */
  const latestOcrResult = ref<OcrResult | null>(null)

  /**
   * 校正: 最新の処理結果
   */
  const latestProofreadResult = ref<ProofreadResult | null>(null)

  /**
   * AST解析文字置換: 保存された置換ルール
   */
  const astReplaceRules = ref<AstReplaceRule[]>([])

  /**
   * ファイルリストを設定
   *
   * 機能: リネーム対象のファイルリストを更新
   * 理由: ファイル選択時の状態更新
   */
  function setRenameFiles(files: FileInfo[]) {
    renameFiles.value = files
  }

  /**
   * OCR結果を保存
   *
   * 機能: OCR処理結果を保存
   * 理由: 処理結果の再利用と履歴管理の準備
   */
  function setOcrResult(result: OcrResult) {
    latestOcrResult.value = result
  }

  /**
   * 校正結果を保存
   *
   * 機能: 校正処理結果を保存
   * 理由: 処理結果の再利用と履歴管理の準備
   */
  function setProofreadResult(result: ProofreadResult) {
    latestProofreadResult.value = result
  }

  /**
   * AST置換ルールを追加
   *
   * 機能: 新しい置換ルールをリストに追加
   * 理由: ユーザー定義のルールを保存
   */
  function addAstReplaceRule(rule: AstReplaceRule) {
    astReplaceRules.value.push(rule)
  }

  /**
   * AST置換ルールを削除
   *
   * 機能: 指定IDのルールを削除
   * 理由: 不要なルールの管理
   */
  function removeAstReplaceRule(ruleId: string) {
    const index = astReplaceRules.value.findIndex((r) => r.id === ruleId)
    if (index !== -1) {
      astReplaceRules.value.splice(index, 1)
    }
  }

  return {
    // 状態
    renameFiles,
    emailTemplates,
    latestOcrResult,
    latestProofreadResult,
    astReplaceRules,

    // アクション
    setRenameFiles,
    setOcrResult,
    setProofreadResult,
    addAstReplaceRule,
    removeAstReplaceRule,
  }
})
