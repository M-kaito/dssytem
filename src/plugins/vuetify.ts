/**
 * Vuetify 3 プラグイン設定
 *
 * 機能: Material Design UIフレームワークの初期化
 * 理由: 美しく統一されたUIコンポーネントを提供
 */

import 'vuetify/styles'
import '@mdi/font/css/materialdesignicons.css'
import { createVuetify } from 'vuetify'
import * as components from 'vuetify/components'
import * as directives from 'vuetify/directives'

// Google Fonts (Noto Sans JP) の読み込み
import '@fontsource/noto-sans-jp/300.css'
import '@fontsource/noto-sans-jp/400.css'
import '@fontsource/noto-sans-jp/500.css'
import '@fontsource/noto-sans-jp/700.css'

/**
 * Vuetifyテーマ設定 - 透明感と質感の設計
 *
 * 機能: ニュートラルトーン基調 + 低彩度アクセントカラー
 * 理由: 光と影の階層による立体的な呼吸感の演出
 * 設計思想: Material Design 3 + グラスモーフィズム
 */
const customTheme = {
  dark: false,
  colors: {
    // プライマリカラー（低彩度青系）
    primary: '#2196F3',
    // セカンダリカラー（ニュートラル）
    secondary: '#757575',
    // アクセントカラー
    accent: '#42A5F5',
    // エラー表示用
    error: '#E53935',
    // 情報表示用
    info: '#2196F3',
    // 成功表示用
    success: '#4CAF50',
    // 警告表示用
    warning: '#FB8C00',
    // 背景色（微細なグレー）
    background: '#FAFAFA',
    // 表面色（カードなど）
    surface: '#FFFFFF',
    // テキスト色（ニュートラル）
    'on-background': '#212121',
    'on-surface': '#212121',
    'on-primary': '#FFFFFF',
    'on-secondary': '#FFFFFF',
    // ボーダー色
    'surface-variant': '#E0E0E0',
    // ホバー色
    'on-surface-variant': '#616161',
  },
  variables: {
    // ボーダー色の詳細設定
    'border-color': '#E0E0E0',
    'border-opacity': 0.12,
    // Elevation（影の階調）
    'shadow-key-umbra-opacity': 0.08,
    'shadow-key-penumbra-opacity': 0.04,
    'shadow-key-ambient-opacity': 0.02,
    // 状態オーバーレイの不透明度
    'hover-opacity': 0.04,
    'focus-opacity': 0.12,
    'selected-opacity': 0.08,
    'activated-opacity': 0.12,
    'pressed-opacity': 0.16,
    'dragged-opacity': 0.08,
  },
}

/**
 * Vuetifyインスタンスの生成
 *
 * すべてのコンポーネントとディレクティブを登録
 * Material Design Iconsをデフォルトのアイコンセットとして使用
 */
export default createVuetify({
  // すべてのVuetifyコンポーネントを登録
  components,
  // すべてのVuetifyディレクティブを登録
  directives,

  // テーマ設定
  theme: {
    defaultTheme: 'customTheme',
    themes: {
      customTheme,
    },
  },

  // アイコン設定
  icons: {
    defaultSet: 'mdi',
  },

  // デフォルトの設定 - 質感と俊敏性の最適化
  defaults: {
    global: {
      // フォント設定
      font: {
        family: '"Noto Sans JP", "Roboto", sans-serif',
      },
    },
    // ボタンのデフォルト設定
    VBtn: {
      variant: 'elevated',
      color: 'primary',
      // 角丸を柔らかく
      rounded: 'lg',
      // 俊敏なトランジション
      ripple: true,
    },
    // カードのデフォルト設定
    VCard: {
      elevation: 1,
      // 角丸を柔らかく
      rounded: 'lg',
      // ボーダーの追加（微細な境界線）
      variant: 'elevated',
    },
    // テキストフィールド
    VTextField: {
      variant: 'outlined',
      density: 'comfortable',
      color: 'primary',
      rounded: 'lg',
    },
    // テキストエリア
    VTextarea: {
      variant: 'outlined',
      density: 'comfortable',
      color: 'primary',
      rounded: 'lg',
    },
    // セレクト
    VSelect: {
      variant: 'outlined',
      density: 'comfortable',
      color: 'primary',
      rounded: 'lg',
    },
    // リスト
    VList: {
      density: 'comfortable',
      rounded: 'lg',
    },
    // リストアイテム
    VListItem: {
      rounded: 'lg',
    },
    // チップ
    VChip: {
      rounded: 'lg',
    },
    // アラート
    VAlert: {
      variant: 'tonal',
      rounded: 'lg',
    },
    // ダイアログ
    VDialog: {
      // 角丸を強調
      rounded: 'xl',
    },
    // Navigation Drawer
    VNavigationDrawer: {
      // エレベーション
      elevation: 3,
    },
    // App Bar
    VAppBar: {
      elevation: 1,
    },
  },
})
