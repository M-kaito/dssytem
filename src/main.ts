/**
 * アプリケーションエントリーポイント
 *
 * 機能: Vueアプリケーションの初期化とマウント
 * 理由: Vuetify、Vue Router、Piniaを統合したSPAの起動
 */

import { createApp } from "vue"
import { createPinia } from "pinia"
import App from "./App.vue"
import router from "./router"
import vuetify from "./plugins/vuetify"
import "./styles/design-system.css"
import "./styles/glass-morphism.css"
import "./styles/transitions.css"
import "./styles/global.css"

/**
 * Vueアプリケーションインスタンスの作成
 *
 * 機能: すべてのプラグインを統合したアプリケーションを構築
 * 理由: SPA（シングルページアプリケーション）として動作させる
 */
const app = createApp(App)

// Piniaプラグインの登録（状態管理）
const pinia = createPinia()
app.use(pinia)

// Vue Routerプラグインの登録（ルーティング）
app.use(router)

// Vuetifyプラグインの登録（UIフレームワーク）
app.use(vuetify)

// DOMへのマウント
app.mount("#app")
