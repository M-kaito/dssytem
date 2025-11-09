# 技術的決定事項

このドキュメントでは、プロジェクトにおける主要な技術的決定とその理由を記録します。

## 2025-11-07: UIフレームワークの選定

### 決定内容
Vuetify 3をUIフレームワークとして採用

### 理由

#### 1. Material Designの実装品質
- Googleが提唱するMaterial Designガイドラインに完全準拠
- 統一感のある美しいデザイン
- アクセシビリティの考慮

#### 2. Vue 3との完全互換性
- Composition API完全サポート
- TypeScript型定義が充実
- Vue 3のパフォーマンス最適化を活用

#### 3. 豊富なコンポーネント
- 80以上のUIコンポーネント
- レイアウトシステム（グリッド、フレックス）
- アニメーション・トランジション

#### 4. Tauriデスクトップアプリとの相性
- レスポンシブデザインがデスクトップに最適
- ナビゲーションドロワーやアプリバーが標準
- テーマカスタマイズが容易

### 代替案との比較

#### Element Plus
- ✅ エンタープライズ向け、豊富なコンポーネント
- ❌ Material Designではない
- ❌ デザインがやや古風

#### Naive UI
- ✅ TypeScript完全対応、軽量
- ❌ コンポーネント数が少ない
- ❌ コミュニティが小さい

#### PrimeVue
- ✅ 多機能、テーマ豊富
- ❌ Material Designではない
- ❌ バンドルサイズが大きい

#### Tailwind CSS + HeadlessUI
- ✅ 完全カスタマイズ可能
- ❌ デザインシステム構築に時間がかかる
- ❌ 初期学習コストが高い

### 影響範囲
- すべてのUIコンポーネント
- テーマシステム
- レスポンシブレイアウト

---

## 2025-11-07: アイコンライブラリの選定

### 決定内容
Material Design Icons (@mdi/font) を採用

### 理由

#### 1. Vuetifyとの統合
- Vuetifyのデフォルトアイコンセット
- 追加設定不要で使用可能
- 一貫したデザイン言語

#### 2. アイコンの豊富さ
- 7000以上のアイコン
- 定期的な更新とメンテナンス
- コミュニティによる貢献

#### 3. 使いやすさ
- シンプルなクラス名（`mdi-home`など）
- サイズ・色の調整が容易
- フォントベースで軽量

### 代替案

#### Font Awesome
- ✅ 有名で広く使われている
- ❌ Vuetifyとの統合に追加設定が必要
- ❌ Proバージョンは有料

#### Iconify
- ✅ 複数のアイコンセットを統合
- ❌ オーバーヘッドが大きい
- ❌ Vuetifyとの統合が複雑

---

## 2025-11-07: TypeScript設定

### 決定内容
厳格なTypeScript設定を使用

### 理由

#### 1. 型安全性の向上
- コンパイル時のエラー検出
- IDE補完の強化
- リファクタリングの安全性

#### 2. 開発効率の向上
- 明確な型情報による可読性向上
- ドキュメントとしての役割
- チーム開発での誤解防止

#### 3. Vuetifyとの相性
- Vuetify 3は完全なTypeScript型定義を提供
- Composition APIとの組み合わせで強力

### 設定内容
```json
{
  "compilerOptions": {
    "target": "ES2020",
    "useDefineForClassFields": true,
    "module": "ESNext",
    "lib": ["ES2020", "DOM", "DOM.Iterable"],
    "skipLibCheck": true,
    "moduleResolution": "bundler",
    "strict": true
  }
}
```

---

## 2025-11-07: コードスタイルとコメント規約

### 決定内容
すべてのコードに日本語コメントを必須とする

### 理由

#### 1. 保守性の向上
- なぜその実装にしたかが明確
- 将来の自分や他の開発者が理解しやすい
- 技術的負債の削減

#### 2. ドキュメントとしての役割
- コードがセルフドキュメント化
- 別途ドキュメントを探す手間が削減
- 設計意図の保存

#### 3. 深い思考の促進
- コメントを書くことで実装を再考
- より良い設計への気づき
- 早期のバグ発見

### コメントフォーマット

```typescript
/**
 * 機能: 何をする関数/コンポーネントか
 * 理由: なぜこの実装が必要か
 * 設計思想: どのような考えで設計したか（オプション）
 */
```

---

## 2025-11-07: ネスト制限ルール

### 決定内容
コードのネストは最大2階層までとする

### 理由

#### 1. 可読性の向上
- 深いネストは理解を困難にする
- フラットなコードは追いやすい

#### 2. 保守性の向上
- 早期リターンで条件分岐が明確
- 関数の責任が明確になる

#### 3. バグの削減
- 複雑な条件分岐を避ける
- テストしやすいコード

### 実装パターン

```typescript
// ❌ 悪い例
function process(data) {
  if (data) {
    if (data.valid) {
      if (data.items) {
        // 処理
      }
    }
  }
}

// ✅ 良い例
function process(data) {
  if (!data) return;
  if (!data.valid) return;
  if (!data.items) return;

  // 処理
}
```

---

## 2025-11-07: Vuetifyテーマ設定

### 決定内容
カスタムテーマでプライマリカラーを `#1867C0` に設定

### 理由

#### 1. ブランドアイデンティティ
- Vuetifyの公式カラーを採用
- Material Designの青系統
- プロフェッショナルな印象

#### 2. アクセシビリティ
- 十分なコントラスト比
- 色覚異常者にも識別しやすい

#### 3. 拡張性
- テーマのカスタマイズが容易
- ダークモード対応の基盤

### カラーパレット
```typescript
colors: {
  primary: '#1867C0',    // メインブランドカラー
  secondary: '#5CBBF6',  // アクセントカラー
  accent: '#005CAF',     // 強調カラー
  error: '#E53935',      // エラー表示
  info: '#2196F3',       // 情報表示
  success: '#4CAF50',    // 成功表示
  warning: '#FB8C00',    // 警告表示
}
```

---

## 2025-11-08: テキスト加工モジュールのアーキテクチャ

### 決定内容
パイプライン形式のテキスト加工システムを採用

### 理由

#### 1. 拡張性の確保
- 新しい変換処理（トランスフォーマー）を追加しやすい
- 各トランスフォーマーは独立したモジュール
- ビジネスロジックの変更がUIに影響しない

#### 2. 再利用性の向上
- パイプラインをプリセットとして保存可能
- JSON形式でエクスポート/インポート
- チーム間でのパイプライン共有

#### 3. テスト可能性
- 各ステップを独立してユニットテスト
- パイプライン全体の統合テスト
- モックによるエッジケーステスト

#### 4. ユーザビリティ
- プレビュー機能で実行前に結果確認
- ステップごとの途中経過表示
- エラー発生時の詳細なフィードバック

### アーキテクチャ構成

```
[フロントエンド]           [バックエンド]
Vue Components    ←→    Tauri Commands
    ↓                        ↓
Tauri API Wrapper  →   commands/
                           ├─ file_commands.rs
                           └─ text_transform_commands.rs
                               ↓
                          core/
                           ├─ text_processor.rs
                           ├─ pipeline.rs
                           └─ transformers/
                               ├─ regex_replace.rs
                               ├─ case_converter.rs
                               ├─ line_filter.rs
                               └─ joiner.rs
                               ↓
                          utils/
                           ├─ file_io.rs
                           └─ error.rs
```

### 代替案との比較

#### 単純な関数呼び出し
- ✅ 実装が簡単
- ❌ 柔軟性に欠ける
- ❌ 拡張が困難
- ❌ 再利用性が低い

#### プラグインシステム
- ✅ 高い拡張性
- ❌ 過剰設計
- ❌ 実装が複雑
- ❌ 初期開発コストが高い

#### パイプライン形式（採用）
- ✅ 適度な拡張性
- ✅ シンプルな設計
- ✅ 再利用性が高い
- ✅ テストしやすい

### 影響範囲
- Rustバックエンド全体の設計
- フロントエンドのAPI呼び出し構造
- データ永続化戦略
- エラーハンドリング方針

---

## 2025-11-08: Result型によるエラーハンドリング

### 決定内容
Rust標準のResult<T, E>型と、thiserrorによるカスタムエラー型を使用

### 理由

#### 1. 型安全性
- コンパイル時にエラーケースの網羅性を保証
- unwrap()の使用を避け、安全な処理を強制
- Option型との明確な使い分け

#### 2. 明示性
- 関数シグネチャでエラーの可能性が明確
- エラーの種類が型で表現される
- ドキュメントとしての役割

#### 3. composability（合成可能性）
- `?`演算子による簡潔なエラー伝播
- map、and_then等のコンビネータ
- 複数のエラー型を統合可能

#### 4. フロントエンドとの親和性
- Tauriコマンドの戻り値がResult型に対応
- JSONシリアライズで詳細なエラー情報を送信
- TypeScript側で型安全なエラーハンドリング

### 実装パターン

```rust
// カスタムエラー型定義（thiserror使用）
#[derive(Debug, thiserror::Error)]
pub enum TextTransformError {
    #[error("ファイルの読み込みに失敗: {0}")]
    FileReadError(String),

    #[error("エンコーディングエラー: {0}")]
    EncodingError(String),

    #[error("正規表現エラー: {0}")]
    RegexError(#[from] regex::Error),

    #[error("パイプライン実行エラー: {0}")]
    PipelineError(String),
}

// Tauriコマンドでの使用
#[tauri::command]
async fn transform_text(
    input: String,
    steps: Vec<TransformStep>,
) -> Result<String, String> {
    execute_pipeline(input, steps)
        .map_err(|e| e.to_string())
}

// ビジネスロジックでの使用
fn execute_pipeline(
    input: String,
    steps: Vec<TransformStep>,
) -> Result<String, TextTransformError> {
    let mut text = input;
    for step in steps {
        text = apply_transform(text, step)?;
    }
    Ok(text)
}
```

### 代替案

#### パニック（panic!）
- ❌ 回復不可能
- ❌ ユーザー体験が悪い
- ❌ エラー情報が失われる

#### Option型
- ❌ エラーの詳細情報がない
- ❌ エラーの種類を区別できない
- ✅ 値の有無のみを表現する場合は適切

#### 例外（他言語）
- ❌ Rustには存在しない
- ❌ 型安全性がない
- ❌ エラーケースが不明瞭

### 影響範囲
- すべてのTauriコマンド
- core/モジュール内の関数
- utils/モジュール内のI/O処理

---

## 2025-11-08: 依存クレートの選定

### 決定内容
以下のクレートを追加採用

```toml
regex = "1.10"              # 正規表現処理
thiserror = "1.0"           # エラー型定義
anyhow = "1.0"              # エラーハンドリング
encoding_rs = "0.8"         # エンコーディング検出
tokio = { version = "1", features = ["full"] }  # 非同期処理
```

### 理由

#### regex - 正規表現処理
- ✅ Rust標準の正規表現ライブラリ
- ✅ 高速で安全
- ✅ Unicode完全サポート
- ✅ マルチライン、ケースインセンシティブ等の機能

#### thiserror - エラー型定義
- ✅ デリブマクロで簡潔なエラー型定義
- ✅ Display/Error trait自動実装
- ✅ エラーチェイン対応
- ✅ 他のエラー型からの変換

#### anyhow - エラーハンドリング
- ✅ 任意のエラー型を統合
- ✅ コンテキスト情報の追加
- ✅ バックトレース対応
- ✅ アプリケーション層で使用

#### encoding_rs - エンコーディング検出
- ✅ WHATWG Encoding Standard準拠
- ✅ UTF-8, Shift-JIS, EUC-JP等対応
- ✅ 高速な変換処理
- ✅ Firefoxで使用実績

#### tokio - 非同期処理
- ✅ Rust標準の非同期ランタイム
- ✅ Tauri 2が内部で使用
- ✅ 非同期ファイルI/O
- ✅ 並行処理対応

### 代替案

#### 正規表現: fancy-regex
- ✅ より高度な正規表現機能
- ❌ パフォーマンスが低い
- ❌ 本プロジェクトには過剰

#### エラー: snafu
- ✅ 強力なエラー処理機能
- ❌ 学習コストが高い
- ❌ thiserrorで十分

#### エンコーディング: chardet
- ✅ 自動検出機能
- ❌ Pythonライブラリのポート
- ❌ encoding_rsの方が高速

### 影響範囲
- Cargo.toml依存関係
- バックエンド全体の実装
- ビルド時間（若干増加）

---

## 今後検討すべき事項

### 高優先度
1. **ルーティング**: Vue Routerの導入タイミング
2. **状態管理**: Piniaの導入要否
3. **データ永続化**: LocalStorage vs Tauri SQLプラグイン

### 中優先度
1. **国際化**: vue-i18nの導入
2. **テスト**: Vitestの設定
3. **CI/CD**: GitHub Actionsの設定

### 低優先度
1. **アニメーション**: GSAP等の導入検討
2. **PWA化**: 可能性の調査
3. **パフォーマンス計測**: ベンチマークツールの導入
