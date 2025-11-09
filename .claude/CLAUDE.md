# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## プロジェクト概要

**D-Creates System** は、Tauri V2 + Vue 3 + Vuetify 3 + TypeScript で構築された、テキスト処理を中心とした便利ツール集デスクトップアプリケーションです。

### 主要技術スタック
- **バックエンド**: Tauri 2.x (Rust)
- **フロントエンド**: Vue 3.5+ (Composition API + `<script setup>`)
- **UIフレームワーク**: Vuetify 3.10+ (Material Design)
- **ビルドツール**: Vite 6.x
- **型システム**: TypeScript 5.6+
- **状態管理**: Pinia 3.x
- **ルーティング**: Vue Router 4.x

## 開発コマンド

### 基本的な開発フロー

```bash
# 依存関係のインストール
npm install

# 開発サーバー起動（Tauri + Viteのホットリロード）
npm run tauri dev

# TypeScriptの型チェック
npm run build  # vue-tsc --noEmit && vite build

# プロダクションビルド（デスクトップアプリケーションのビルド）
npm run tauri build
```

### Rustバックエンド関連

```bash
# Rustのフォーマット
cd src-tauri && cargo fmt

# Rustのリントチェック
cd src-tauri && cargo clippy

# Rustの単体テスト実行
cd src-tauri && cargo test

# Cargoの依存関係更新
cd src-tauri && cargo update
```

## アーキテクチャ設計の重要原則

### Tauri V2ベストプラクティス

1. **コマンド定義（Rust側）**
   - すべてのコマンドは `src-tauri/src/lib.rs` または専用モジュールで定義
   - `#[tauri::command]` マクロを使用
   - Result型を使用した安全なエラーハンドリング
   - serde によるシリアライズ/デシリアライズ

```rust
// 良い例: Result型を返す
#[tauri::command]
fn process_file(path: String) -> Result<String, String> {
    // 処理...
    Ok(result)
}
```

2. **フロントエンドからの呼び出し**
   - `@tauri-apps/api` の `invoke` を使用
   - TypeScriptの型定義を必ず追加

```typescript
import { invoke } from '@tauri-apps/api/core'

// 型安全な呼び出し
const result = await invoke<string>('process_file', { path: filePath })
```

3. **セキュリティ**
   - `tauri.conf.json` の allowlist でAPIアクセスを制限
   - 不要なプラグインは有効化しない
   - ユーザー入力は必ずバリデーション

### Rustバックエンド構造

```
src-tauri/
├── src/
│   ├── main.rs          # エントリーポイント
│   ├── lib.rs           # Tauriアプリケーション設定とコマンド登録
│   ├── commands/        # [計画中] Tauriコマンド定義（フロントエンドから呼び出し可能）
│   ├── core/            # [計画中] ビジネスロジック（コマンドから分離）
│   └── utils/           # [計画中] 共通ユーティリティ
├── Cargo.toml           # Rust依存関係定義
└── tauri.conf.json      # Tauri設定ファイル
```

**重要**: 現在はシンプルな `greet` コマンドのみ実装されています。今後の拡張では、コマンド層（`commands/`）とビジネスロジック層（`core/`）を明確に分離してください。

### フロントエンド構造

```
src/
├── main.ts              # Vue アプリケーションエントリーポイント
├── App.vue              # ルートコンポーネント
├── router/              # Vue Router設定
├── stores/              # Pinia状態管理
│   ├── app.ts          # アプリケーション全体の状態
│   └── tools.ts        # ツール関連の状態
├── views/               # ページコンポーネント
│   ├── HomeView.vue
│   └── tools/          # 各種ツールのビュー
├── components/          # 再利用可能なコンポーネント
│   └── layout/         # レイアウトコンポーネント
├── types/               # TypeScript型定義
│   ├── common.ts
│   └── tools.ts
└── plugins/             # Vueプラグイン設定
    └── vuetify.ts      # Vuetify設定
```

## コーディング規約

### Vue 3 Composition API

- **必須**: `<script setup>` 構文を使用
- **リアクティブ変数**: `ref()` または `reactive()` を使用
- **コンポーネント名**: PascalCase（例: `AppBar.vue`, `NavigationDrawer.vue`）
- **プロップ定義**: `defineProps<T>()` でTypeScript型を使用

```vue
<script setup lang="ts">
import { ref, computed } from 'vue'

// プロップ定義（型安全）
interface Props {
  title: string
  count?: number
}

const props = defineProps<Props>()

// リアクティブな状態
const isOpen = ref(false)

// 算出プロパティ
const displayCount = computed(() => props.count ?? 0)
</script>
```

### Vuetifyコンポーネント使用ガイドライン

- **レイアウト**: `v-app`, `v-app-bar`, `v-navigation-drawer`, `v-main` を活用
- **グリッドシステム**: `v-container`, `v-row`, `v-col` でレスポンシブレイアウト
- **カード**: 情報のまとまりは `v-card` で表現
- **アイコン**: Material Design Icons (`mdi-*`) を使用

### TypeScript型定義

- すべての関数に型注釈を追加
- `any` 型の使用は避け、適切な型定義を作成
- 共通型は `src/types/` に定義
- Tauri コマンドのレスポンス型は必ず定義

```typescript
// types/tools.ts に定義
export interface FileInfo {
  path: string
  originalName: string
  newName: string
  size: number
}

// 使用例
import type { FileInfo } from '@/types/tools'

async function loadFiles(): Promise<FileInfo[]> {
  return await invoke<FileInfo[]>('get_files')
}
```

## Rustバックエンド開発のベストプラクティス

### エラーハンドリング

Tauri コマンドでは、必ず `Result<T, E>` 型を返してください。

```rust
use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct AppError {
    message: String,
}

impl From<std::io::Error> for AppError {
    fn from(err: std::io::Error) -> Self {
        AppError {
            message: err.to_string(),
        }
    }
}

#[tauri::command]
fn read_file(path: String) -> Result<String, AppError> {
    let content = std::fs::read_to_string(&path)?;
    Ok(content)
}
```

### ファイルI/O処理

- パスの扱いには `std::path::PathBuf` を使用
- エンコーディングは UTF-8 と Shift-JIS に対応予定
- バックアップ機能を実装する場合は、元のファイルを保存

### 非同期処理

- I/O処理が多い場合は `async`/`await` を使用
- Tokioランタイムの活用を検討（`tauri.conf.json` で設定可能）

## 特定機能の実装ガイド

### 新しいツールページの追加手順

1. **型定義を作成** (`src/types/tools.ts`)
2. **Rustコマンドを実装** (`src-tauri/src/lib.rs` または専用モジュール)
3. **Vueビューを作成** (`src/views/tools/YourToolView.vue`)
4. **ルートを追加** (`src/router/index.ts`)
5. **ナビゲーションに追加** (`src/components/layout/NavigationDrawer.vue`)
6. **状態管理が必要なら** Piniaストアに追加 (`src/stores/tools.ts`)

### Tauri プラグインの追加

```bash
# プラグインのインストール例（ファイルシステム）
npm install @tauri-apps/plugin-fs
cd src-tauri
cargo add tauri-plugin-fs
```

`src-tauri/src/lib.rs` に登録:

```rust
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![greet])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

## テストとビルド

### 型チェック

実装後は必ず TypeScript の型チェックを実行:

```bash
npm run build  # vue-tsc を実行
```

### デバッグモード

開発時は `npm run tauri dev` を使用。Rustのログは `println!()` または `log` クレートを使用。

### プロダクションビルド

```bash
# 最終ビルド
npm run tauri build

# ビルド成果物は以下に生成される
# Linux: src-tauri/target/release/bundle/
# Windows: src-tauri/target/release/bundle/
# macOS: src-tauri/target/release/bundle/
```

## ドキュメント管理

このプロジェクトでは、技術的決定と設計の経緯を記録する文化があります。

- **[docs/TODO.md](docs/TODO.md)**: 未実装タスクと優先順位
- **[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)**: システムアーキテクチャ設計
- **[docs/DECISIONS.md](docs/DECISIONS.md)**: 技術的決定事項とその理由

新しい機能を追加する際は、必ずこれらのドキュメントを確認・更新してください。

## よくある問題と解決方法

### Tauri開発サーバーが起動しない

```bash
# ポート1420が使用中の場合
# vite.config.ts でポート番号を変更
```

### Rustのコンパイルエラー

```bash
# 依存関係の再ビルド
cd src-tauri
cargo clean
cargo build
```

### TypeScript型エラー

```bash
# node_modules の再インストール
rm -rf node_modules package-lock.json
npm install
```

## パフォーマンス考慮事項

- **大量のファイル処理**: Rustバックエンドで並列処理を実装（Rayon等）
- **UIの応答性**: 重い処理は必ずバックエンドで実行
- **バンドルサイズ**: Vite のコード分割を活用（遅延ロード）

## セキュリティ注意事項

- ユーザーからのパス入力は必ずバリデーション
- Tauri の allowlist で不要なAPIは無効化
- 外部コマンド実行時はサニタイズ必須
- 本番ビルドではデバッグログを無効化
