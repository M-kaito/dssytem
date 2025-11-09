# アーキテクチャ設計書

## プロジェクト概要

**プロジェクト名**: D-Creates System
**技術スタック**: Tauri 2 + Vue 3 + Vuetify 3 + TypeScript
**目的**: モダンで美しいデスクトップアプリケーションの構築

## 技術スタック詳細

### フロントエンド

#### Vue 3 (Composition API)
- **バージョン**: ^3.5.13
- **理由**: リアクティブで保守性の高いUIを構築
- **使用機能**:
  - `<script setup>` 構文
  - Composition API (`ref`, `computed`, `watch` など)

#### Vuetify 3
- **バージョン**: ^3.7.0
- **理由**: Material Design準拠の美しいUIコンポーネント群を提供
- **主要コンポーネント**:
  - `v-app`: アプリケーションのルートコンテナ
  - `v-app-bar`: ヘッダー/ツールバー
  - `v-navigation-drawer`: サイドメニュー
  - `v-card`: カードレイアウト
  - `v-btn`, `v-text-field`, `v-icon`: 基本UIコンポーネント

#### Material Design Icons
- **パッケージ**: @mdi/font
- **理由**: 豊富なアイコンセットで統一感のあるデザイン
- **使用例**: `mdi-home`, `mdi-cog`, `mdi-information`

#### TypeScript
- **バージョン**: ~5.6.2
- **理由**: 型安全性による開発効率とバグ削減

### バックエンド

#### Tauri 2
- **バージョン**: 2.x
- **理由**:
  - 軽量（Electronと比較して10分の1以下のサイズ）
  - セキュア（Rustによる安全なバックエンド）
  - クロスプラットフォーム対応

#### Rust
- **使用用途**: バックエンドロジック、システムAPI呼び出し
- **Tauriコマンド**: フロントエンドとバックエンドの橋渡し

### ビルドツール

#### Vite
- **バージョン**: ^6.0.3
- **理由**:
  - 高速な開発サーバー起動
  - 効率的なHMR（Hot Module Replacement）
  - 最適化されたプロダクションビルド

## ディレクトリ構造

```
d-creates-system/
├── src/                      # フロントエンドソースコード
│   ├── assets/              # 静的アセット（画像、アイコンなど）
│   ├── components/          # Vueコンポーネント
│   ├── plugins/             # Vueプラグイン
│   │   └── vuetify.ts      # Vuetify設定
│   ├── App.vue             # ルートコンポーネント
│   └── main.ts             # エントリーポイント
├── src-tauri/               # Tauriバックエンド
│   ├── src/                # Rustソースコード
│   ├── icons/              # アプリアイコン
│   └── Cargo.toml          # Rust依存関係
├── public/                  # 公開静的ファイル
├── docs/                    # プロジェクトドキュメント
│   ├── ARCHITECTURE.md     # このファイル
│   ├── DECISIONS.md        # 技術的決定事項
│   └── TODO.md             # タスク管理
├── package.json            # Node.js依存関係
├── tsconfig.json           # TypeScript設定
└── vite.config.ts          # Vite設定
```

## アプリケーション構造

### レイアウト設計

```
┌─────────────────────────────────────────┐
│  App Bar (v-app-bar)                    │
│  - タイトル                              │
│  - ナビゲーションアイコン                │
│  - アクションボタン                      │
├──────────┬──────────────────────────────┤
│          │                              │
│ Nav      │  Main Content (v-main)       │
│ Drawer   │                              │
│          │  - ウェルカムカード           │
│ - ホーム  │  - 挨拶フォーム              │
│ - 設定   │  - 機能紹介カード            │
│ - About  │                              │
│          │                              │
└──────────┴──────────────────────────────┘
```

### コンポーネント階層

```
App.vue (ルート)
├── v-app (Vuetifyアプリケーションコンテナ)
│   ├── v-app-bar (ヘッダー)
│   ├── v-navigation-drawer (サイドメニュー)
│   └── v-main (メインコンテンツ)
│       └── v-container
│           ├── ウェルカムセクション
│           │   └── v-card
│           └── 機能紹介セクション
│               └── v-row > v-col > v-card
```

## データフロー

### フロントエンド → バックエンド

```
Vue Component (App.vue)
    ↓
invoke("greet", { name })  // Tauri APIコール
    ↓
Rust Backend (src-tauri/src/lib.rs)
    ↓
#[tauri::command] greet(name: &str)
    ↓
Response (String)
    ↓
Vue Component (greetMsg表示)
```

## テーマ設計

### カラーパレット

- **Primary**: `#1867C0` - メインブランドカラー
- **Secondary**: `#5CBBF6` - アクセントカラー
- **Success**: `#4CAF50` - 成功メッセージ
- **Error**: `#E53935` - エラーメッセージ
- **Warning**: `#FB8C00` - 警告メッセージ
- **Info**: `#2196F3` - 情報メッセージ

### レスポンシブデザイン

Vuetifyのグリッドシステムを使用：
- **Extra Small (xs)**: < 600px
- **Small (sm)**: 600px - 960px
- **Medium (md)**: 960px - 1264px
- **Large (lg)**: 1264px - 1904px
- **Extra Large (xl)**: > 1904px

## 開発ワークフロー

### 開発環境

```bash
# 依存パッケージのインストール
npm install

# 開発サーバー起動（ホットリロード有効）
npm run tauri dev

# プロダクションビルド
npm run build
npm run tauri build
```

### コーディング規約

1. **TypeScript**: すべての新規ファイルはTypeScriptで記述
2. **Composition API**: Vue 3のComposition APIを使用
3. **コメント**: 日本語で機能、理由、設計思想を記載
4. **ネスト**: 最大2階層まで
5. **早期リターン**: ガード節を使用してネストを削減

## パフォーマンス最適化

### フロントエンド
- Viteによる高速なビルドとHMR
- Vuetifyのツリーシェイキングによる最小バンドルサイズ
- 遅延ロード（今後実装予定）

### バックエンド
- Rustによる高速なネイティブコード実行
- 最小限のメモリフットプリント

## セキュリティ

- TauriのAllowlist機能でAPIアクセスを制限
- Rustによるメモリセーフなバックエンド
- XSS対策：Vueの自動エスケープ機能

## 今後の拡張計画

1. **ルーティング**: Vue Routerの導入
2. **状態管理**: Piniaの導入
3. **データ永続化**: Tauri SQLプラグインの使用
4. **通知機能**: Tauri Notificationプラグイン
5. **ファイルシステム**: Tauri FSプラグイン
