<!--
  HomeView - 統合グループウェアダッシュボード

  機能: 業務効率化のための中央ハブ
  理由: チャット・売上・ニュース・便利ツールを一元管理
  設計思想: 2カラムレイアウトによる情報階層の明確化
-->

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { useRouter } from 'vue-router'

const router = useRouter()

/**
 * アニメーション制御フラグ
 *
 * 機能: ウィジェットのステガードアニメーション
 * 理由: 優先度順に視線を誘導
 */
const showHero = ref(false)
const showLeftWidgets = ref(false)
const showRightWidgets = ref(false)


/**
 * 通知データ（モック）
 *
 * 機能: 未読通知の表示
 * 理由: 重要な情報をすぐに確認できる
 */
const notifications = ref([
  { id: 1, type: 'chat', title: '開発チーム', message: '新しいメッセージが3件あります', time: '5分前', unread: true },
  { id: 2, type: 'survey', title: 'アンケート', message: '社内満足度調査にご協力ください', time: '1時間前', unread: true },
  { id: 3, type: 'news', title: 'お知らせ', message: '来週の全体会議について', time: '3時間前', unread: false },
])

/**
 * 売上データ（モック）
 *
 * 機能: 売上概要の表示
 * 理由: ビジネス状況をリアルタイムで把握
 */
const salesData = ref({
  today: 2450000,
  yesterday: 2100000,
  thisMonth: 45800000,
  lastMonth: 42300000,
  growth: '+8.3%',
})

/**
 * アクティビティフィード（モック）
 *
 * 機能: 最近の活動を時系列表示
 * 理由: 社内の動きを可視化
 */
const activities = ref([
  { id: 1, type: 'chat', icon: 'mdi-message', text: '開発チーム: プロジェクトの進捗報告', time: '5分前' },
  { id: 2, type: 'news', icon: 'mdi-newspaper', text: '【重要】来週の全体会議について', time: '1時間前' },
  { id: 3, type: 'survey', icon: 'mdi-poll', text: '新しいアンケート: 社内満足度調査', time: '2時間前' },
  { id: 4, type: 'chat', icon: 'mdi-message', text: '営業チーム: 新規案件の相談', time: '3時間前' },
  { id: 5, type: 'news', icon: 'mdi-newspaper', text: '月次売上レポートを公開しました', time: '5時間前' },
])

/**
 * ツール情報の定義（使用頻度を追加）
 *
 * 機能: 各ツールの概要とアクセスパスを管理
 * 理由: よく使うツールを視覚的に強調
 */
const tools = [
  {
    title: 'ファイル名一括変換',
    description: '複数のファイルを一括でリネーム',
    icon: 'mdi-file-replace',
    color: 'primary',
    path: '/tools/file-rename',
    usage: 'high',
  },
  {
    title: 'メール文章作成支援',
    description: 'テンプレートとLLMでメール作成',
    icon: 'mdi-email-edit',
    color: 'success',
    path: '/tools/email-assist',
    usage: 'high',
  },
  {
    title: 'OCR',
    description: '画像からテキストを抽出',
    icon: 'mdi-text-recognition',
    color: 'info',
    path: '/tools/ocr',
    usage: 'medium',
  },
  {
    title: '校正',
    description: 'テキストの誤字脱字をチェック',
    icon: 'mdi-spellcheck',
    color: 'warning',
    path: '/tools/proofread',
    usage: 'medium',
  },
  {
    title: 'AST解析文字置換',
    description: 'コードの構造を解析して置換',
    icon: 'mdi-code-tags',
    color: 'error',
    path: '/tools/text-replace',
    usage: 'low',
  },
]

/**
 * クイックアクションショートカット
 *
 * 機能: よく使う機能への素早いアクセス
 * 理由: 業務効率の向上
 */
const quickActions = [
  { icon: 'mdi-message-plus', label: 'チャット', action: () => console.log('チャット') },
  { icon: 'mdi-poll', label: 'アンケート', action: () => console.log('アンケート') },
  { icon: 'mdi-file-document', label: 'ドキュメント', action: () => console.log('ドキュメント') },
]

/**
 * ページマウント時の処理
 *
 * 機能: ステガードアニメーションの開始
 * 理由: 優先度順に視線を誘導（Hero → 左 → 右）
 */
onMounted(() => {
  setTimeout(() => { showHero.value = true }, 50)
  setTimeout(() => { showLeftWidgets.value = true }, 200)
  setTimeout(() => { showRightWidgets.value = true }, 350)
})

/**
 * ツールカードのクリック処理
 *
 * 機能: 該当するツールページへ遷移
 * 理由: ユーザーフレンドリーなナビゲーション
 */
function navigateToTool(path: string) {
  router.push(path)
}

/**
 * 通知のクリック処理
 *
 * 機能: 通知の詳細を表示（将来実装）
 * 理由: 情報へのアクセス性向上
 */
function handleNotificationClick(notification: any) {
  console.log('通知クリック:', notification)
  // 将来的に詳細ダイアログまたはページ遷移
}
</script>

<template>
  <v-container fluid class="dashboard-container">
    <!-- Heroセクション - 最高優先度（elevation-4） -->
    <Transition name="fade-slide-down">
      <v-row v-if="showHero" justify="center" class="mb-6">
        <v-col cols="12">
          <v-card elevation="4" class="hero-card glass-hero pa-6">
            <div class="d-flex align-center justify-space-between flex-wrap">
              <div class="hero-greeting">
                <h1 class="text-h4 text-neutral-800 mb-2">
                  D-Creates System
                </h1>
                <p class="text-body-1 text-neutral-600">
                  便利ツールで業務を効率化
                </p>
              </div>
              <div class="hero-actions d-flex ga-2">
                <v-btn
                  v-for="action in quickActions"
                  :key="action.label"
                  :prepend-icon="action.icon"
                  variant="tonal"
                  class="hover-lift"
                  @click="action.action"
                >
                  {{ action.label }}
                </v-btn>
              </div>
            </div>
          </v-card>
        </v-col>
      </v-row>
    </Transition>

    <!-- 2カラムレイアウト -->
    <v-row>
      <!-- 左カラム: 優先度の高いウィジェット（40%） -->
      <v-col cols="12" md="5" lg="4">
        <Transition name="fade-slide-up">
          <div v-if="showLeftWidgets" class="left-widgets">
            <!-- 通知ウィジェット（高優先度、elevation-3） -->
            <v-card elevation="3" class="widget-card glass-primary mb-4">
              <v-card-title class="d-flex align-center pa-4">
                <v-icon color="primary" class="mr-2">mdi-bell</v-icon>
                <span class="text-h6">通知</span>
                <v-spacer></v-spacer>
                <v-chip size="small" color="primary">{{ notifications.filter(n => n.unread).length }}</v-chip>
              </v-card-title>
              <v-divider class="divider-subtle"></v-divider>
              <v-list class="transparent pa-0" density="compact">
                <v-list-item
                  v-for="notification in notifications"
                  :key="notification.id"
                  class="notification-item"
                  @click="handleNotificationClick(notification)"
                >
                  <template v-slot:prepend>
                    <v-badge
                      :model-value="notification.unread"
                      dot
                      color="primary"
                      inline
                    >
                      <v-icon
                        :color="notification.unread ? 'primary' : 'neutral-400'"
                        size="small"
                      >
                        {{ notification.type === 'chat' ? 'mdi-message' : notification.type === 'survey' ? 'mdi-poll' : 'mdi-information' }}
                      </v-icon>
                    </v-badge>
                  </template>
                  <v-list-item-title class="text-body-2 font-weight-medium">
                    {{ notification.title }}
                  </v-list-item-title>
                  <v-list-item-subtitle class="text-caption">
                    {{ notification.message }}
                  </v-list-item-subtitle>
                  <template v-slot:append>
                    <span class="text-caption text-neutral-500">{{ notification.time }}</span>
                  </template>
                </v-list-item>
              </v-list>
            </v-card>

            <!-- 売上概要ウィジェット（elevation-2） -->
            <v-card elevation="2" class="widget-card glass-card mb-4">
              <v-card-title class="d-flex align-center pa-4">
                <v-icon color="success" class="mr-2">mdi-chart-line</v-icon>
                <span class="text-h6">売上概要</span>
              </v-card-title>
              <v-divider class="divider-subtle"></v-divider>
              <v-card-text class="pa-4">
                <div class="sales-overview">
                  <div class="sales-item mb-3">
                    <div class="d-flex justify-space-between align-center mb-1">
                      <span class="text-body-2 text-neutral-600">本日</span>
                      <span class="text-h6 text-neutral-800">¥{{ salesData.today.toLocaleString() }}</span>
                    </div>
                    <v-progress-linear
                      :model-value="(salesData.today / salesData.yesterday) * 100"
                      color="success"
                      height="4"
                      rounded
                    ></v-progress-linear>
                  </div>
                  <div class="sales-item mb-3">
                    <div class="d-flex justify-space-between align-center mb-1">
                      <span class="text-body-2 text-neutral-600">今月</span>
                      <span class="text-h6 text-neutral-800">¥{{ salesData.thisMonth.toLocaleString() }}</span>
                    </div>
                    <v-progress-linear
                      :model-value="(salesData.thisMonth / salesData.lastMonth) * 100"
                      color="primary"
                      height="4"
                      rounded
                    ></v-progress-linear>
                  </div>
                  <v-chip color="success" variant="tonal" size="small">
                    <v-icon start size="small">mdi-trending-up</v-icon>
                    {{ salesData.growth }} 前月比
                  </v-chip>
                </div>
              </v-card-text>
            </v-card>

            <!-- ショートカットウィジェット（elevation-1） -->
            <v-card elevation="1" class="widget-card glass-card">
              <v-card-title class="d-flex align-center pa-4">
                <v-icon color="info" class="mr-2">mdi-lightning-bolt</v-icon>
                <span class="text-h6">クイックアクセス</span>
              </v-card-title>
              <v-divider class="divider-subtle"></v-divider>
              <v-card-text class="pa-4">
                <v-row dense>
                  <v-col
                    v-for="tool in tools.filter(t => t.usage === 'high')"
                    :key="tool.path"
                    cols="12"
                  >
                    <v-btn
                      block
                      variant="tonal"
                      :color="tool.color"
                      :prepend-icon="tool.icon"
                      class="hover-lift justify-start"
                      @click="navigateToTool(tool.path)"
                    >
                      {{ tool.title }}
                    </v-btn>
                  </v-col>
                </v-row>
              </v-card-text>
            </v-card>
          </div>
        </Transition>
      </v-col>

      <!-- 右カラム: アクティビティフィードとツールグリッド（60%） -->
      <v-col cols="12" md="7" lg="8">
        <Transition name="fade-slide-up">
          <div v-if="showRightWidgets" class="right-widgets">
            <!-- アクティビティフィード（elevation-2） -->
            <v-card elevation="2" class="widget-card glass-card mb-4">
              <v-card-title class="d-flex align-center pa-4">
                <v-icon color="info" class="mr-2">mdi-timeline</v-icon>
                <span class="text-h6">最近のアクティビティ</span>
              </v-card-title>
              <v-divider class="divider-subtle"></v-divider>
              <v-list class="transparent pa-0" density="compact">
                <v-list-item
                  v-for="activity in activities"
                  :key="activity.id"
                  class="activity-item"
                >
                  <template v-slot:prepend>
                    <v-avatar size="32" :color="activity.type === 'chat' ? 'primary' : activity.type === 'news' ? 'info' : 'warning'" variant="tonal">
                      <v-icon size="small">{{ activity.icon }}</v-icon>
                    </v-avatar>
                  </template>
                  <v-list-item-title class="text-body-2">
                    {{ activity.text }}
                  </v-list-item-title>
                  <template v-slot:append>
                    <span class="text-caption text-neutral-500">{{ activity.time }}</span>
                  </template>
                </v-list-item>
              </v-list>
            </v-card>

            <!-- ツールグリッド（elevation-1） -->
            <v-card elevation="1" class="widget-card glass-card">
              <v-card-title class="d-flex align-center pa-4">
                <v-icon color="warning" class="mr-2">mdi-toolbox</v-icon>
                <span class="text-h6">便利ツール</span>
              </v-card-title>
              <v-divider class="divider-subtle"></v-divider>
              <v-card-text class="pa-4">
                <v-row dense>
                  <v-col
                    v-for="(tool, index) in tools"
                    :key="tool.path"
                    cols="12"
                    sm="6"
                    lg="4"
                  >
                    <v-card
                      elevation="0"
                      class="tool-card glass-surface pa-4 hover-lift"
                      :style="{ transitionDelay: `${index * 50}ms` }"
                      @click="navigateToTool(tool.path)"
                    >
                      <div class="text-center">
                        <div class="tool-icon-wrapper mb-2">
                          <v-avatar size="48" :color="tool.color" variant="tonal">
                            <v-icon :color="tool.color" size="24">{{ tool.icon }}</v-icon>
                          </v-avatar>
                        </div>
                        <div class="tool-title text-body-2 font-weight-medium mb-1">
                          {{ tool.title }}
                        </div>
                        <div class="tool-description text-caption text-neutral-600">
                          {{ tool.description }}
                        </div>
                        <v-chip
                          v-if="tool.usage === 'high'"
                          size="x-small"
                          color="primary"
                          variant="tonal"
                          class="mt-2"
                        >
                          よく使う
                        </v-chip>
                      </div>
                    </v-card>
                  </v-col>
                </v-row>
              </v-card-text>
            </v-card>
          </div>
        </Transition>
      </v-col>
    </v-row>
  </v-container>
</template>

<style scoped lang="css">
/**
 * ダッシュボードのスタイル - 2カラムレイアウト + 戦略的な視覚階層
 *
 * 機能: グループウェアの情報密度と優先度を視覚化
 * 理由: プロフェッショナルな業務管理UIの実現
 * 設計思想: elevation-1〜4による明確な情報階層
 */

/* コンテナ */
.dashboard-container {
  padding: var(--spacing-4);
  max-width: 1600px;
  margin: 0 auto;
}

/* ========================================
   Heroセクション（elevation-4）
   ======================================== */

.hero-card {
  border: 1px solid rgba(0, 0, 0, 0.08);
  position: relative;
  overflow: hidden;
}

.glass-hero {
  background: linear-gradient(
    135deg,
    rgba(33, 150, 243, 0.05) 0%,
    rgba(255, 255, 255, 0.95) 100%
  );
  backdrop-filter: blur(var(--blur-xl)) saturate(180%);
  -webkit-backdrop-filter: blur(var(--blur-xl)) saturate(180%);
}

.hero-greeting h1 {
  font-weight: var(--font-weight-medium);
  letter-spacing: var(--letter-spacing-tight);
}

.hero-actions {
  gap: var(--spacing-2);
}

/* ========================================
   左カラム: 優先ウィジェット
   ======================================== */

.left-widgets {
  display: flex;
  flex-direction: column;
}

/* 通知ウィジェット（elevation-3、最重要） */
.glass-primary {
  background: rgba(33, 150, 243, 0.03);
  backdrop-filter: blur(var(--blur-lg)) saturate(180%);
  -webkit-backdrop-filter: blur(var(--blur-lg)) saturate(180%);
  border: 1px solid rgba(33, 150, 243, 0.15);
}

.notification-item {
  border-radius: var(--radius-md);
  margin: var(--spacing-1) var(--spacing-2);
  transition: background var(--duration-quick) var(--ease-standard);
  cursor: pointer;
}

.notification-item:hover {
  background: rgba(33, 150, 243, 0.05);
}

/* 売上概要 */
.sales-overview {
  min-height: 140px;
}

.sales-item {
  position: relative;
}

/* ========================================
   右カラム: アクティビティとツール
   ======================================== */

.right-widgets {
  display: flex;
  flex-direction: column;
}

/* アクティビティフィード */
.activity-item {
  border-radius: var(--radius-md);
  margin: var(--spacing-1) var(--spacing-2);
  transition: background var(--duration-quick) var(--ease-standard);
}

.activity-item:hover {
  background: rgba(0, 0, 0, 0.02);
}

/* ツールカード */
.tool-card {
  cursor: pointer;
  border: 1px solid rgba(0, 0, 0, 0.06);
  border-radius: var(--radius-lg);
  position: relative;
  overflow: hidden;
  transition:
    transform var(--duration-quick) var(--ease-standard),
    box-shadow var(--duration-quick) var(--ease-standard),
    background var(--duration-quick) var(--ease-standard);
}

.glass-surface {
  background: rgba(255, 255, 255, 0.6);
  backdrop-filter: blur(var(--blur-sm)) saturate(140%);
  -webkit-backdrop-filter: blur(var(--blur-sm)) saturate(140%);
}

.tool-card:hover {
  transform: translateY(-2px);
  box-shadow: var(--elevation-2);
  background: rgba(255, 255, 255, 0.85);
}

.tool-card:active {
  transform: translateY(-1px) scale(0.98);
}

.tool-icon-wrapper {
  display: flex;
  justify-content: center;
  align-items: center;
}

.tool-title {
  font-weight: var(--font-weight-medium);
  color: var(--neutral-800);
  line-height: var(--line-height-tight);
}

.tool-description {
  color: var(--neutral-600);
  line-height: var(--line-height-normal);
}

/* ========================================
   共通スタイル
   ======================================== */

.widget-card {
  border-radius: var(--radius-xl);
  border: 1px solid rgba(0, 0, 0, 0.06);
}

.divider-subtle {
  opacity: 0.12;
}

.transparent {
  background: transparent !important;
}

.text-neutral-800 {
  color: var(--neutral-800);
}

.text-neutral-600 {
  color: var(--neutral-600);
}

.text-neutral-500 {
  color: var(--neutral-500);
}

.text-neutral-400 {
  color: var(--neutral-400);
}

/* ========================================
   ページ遷移アニメーション
   ======================================== */

/* 上からフェードイン（Hero用） */
.fade-slide-down-enter-active {
  transition:
    opacity var(--duration-complex) var(--ease-decelerate),
    transform var(--duration-complex) var(--ease-decelerate);
}

.fade-slide-down-enter-from {
  opacity: 0;
  transform: translateY(-20px);
}

.fade-slide-down-enter-to {
  opacity: 1;
  transform: translateY(0);
}

/* 下からフェードイン（ウィジェット用） */
.fade-slide-up-enter-active {
  transition:
    opacity var(--duration-complex) var(--ease-decelerate),
    transform var(--duration-complex) var(--ease-decelerate);
}

.fade-slide-up-enter-from {
  opacity: 0;
  transform: translateY(20px);
}

.fade-slide-up-enter-to {
  opacity: 1;
  transform: translateY(0);
}

/* ========================================
   レスポンシブ調整
   ======================================== */

@media (max-width: 960px) {
  .dashboard-container {
    padding: var(--spacing-3);
  }

  .hero-actions {
    width: 100%;
    margin-top: var(--spacing-3);
  }

  .hero-actions .v-btn {
    flex: 1;
  }
}
</style>
