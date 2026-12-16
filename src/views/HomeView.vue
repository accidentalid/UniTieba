<script setup lang="ts">
import { computed, watch, type PropType } from 'vue'
import Icon from '../components/ui/Icon.vue'
import SegmentedControl from '../components/ui/SegmentedControl.vue'
import IconButton from '../components/ui/IconButton.vue'
import BackToTop from '../components/ui/BackToTop.vue'
import ThreadCard from '../components/post/ThreadCard.vue'
import BlockedThreads from '../components/post/BlockedThreads.vue'
import LoadMore from '../components/ui/LoadMore.vue'
import HotTopics from './rails/HotTopics.vue'
import RecentForums from './rails/RecentForums.vue'
import HotBoard from './rails/HotBoard.vue'
import { call } from '../lib/api'
import { commands, type FeedThread } from '../bindings'
import { usePaged } from '../composables/usePaged'
import { session } from '../stores/session'
import { hotTabs, rememberHotTabs } from '../stores/explore'
import { navigate, type Pane, type Route } from '../stores/workspace.ts'
import { openModal } from '../stores/ui'
import { isThreadBlocked, settings } from '../stores/settings.ts'

const props = defineProps({
  tabId: String,
  route: { type: Object as PropType<Route>, required: true },
  pane: String as PropType<Pane>,
  reload: Number
})

const CHANNELS = [
  { value: 'following', label: '关注' },
  { value: 'recommended', label: '推荐' },
  { value: 'hot', label: '热门' }
]

const channel = computed(() => {
  const value = props.route.channel
  if (!value && session.ready && !session.user) return 'hot'
  return value === 'following' || value === 'hot' ? value : 'recommended'
})
const channelModel = computed({
  get: () => channel.value,
  set: (value: string) =>
    navigate(
      { ...props.route, channel: value, tab: value === 'hot' ? props.route.tab : undefined },
      { tabId: props.tabId, replace: true }
    )
})

const hotTab = computed(() => props.route.tab || 'all')
const hotTabList = computed(() => [{ code: 'all', name: '全部' }, ...hotTabs.value])

function selectHotTab(code: string) {
  navigate(
    { ...props.route, channel: 'hot', tab: code === 'all' ? undefined : code },
    { tabId: props.tabId, replace: true }
  )
}

/** 翻页游标：推荐流用页码；关注流用上一页带回的 pageTag 和请求时间戳。 */
interface Cursor {
  page: number
  tag: string
  at: number
}

interface Page {
  items: FeedThread[]
  next: Cursor | null
}

/** 关注流和推荐流都要登录态；游客只有热门流能看。 */
const needLogin = computed(() => channel.value !== 'hot' && session.ready && !session.user)

/** 标题栏刷新之后，下一次拉推荐流首页时换一批。 */
let fresh = false

async function fetchBatch(cursor: Cursor): Promise<Page> {
  if (needLogin.value) return { items: [], next: null }
  if (channel.value === 'following') {
    // 关注的人回复了某帖时，卡片打开的是那个帖子
    const data = await call(commands.getUserlike(cursor.tag, cursor.at))
    return {
      items: data.items.map((item) => item.thread),
      next: data.page.hasMore ? { page: cursor.page + 1, tag: data.page.pageTag, at: data.page.requestUnix } : null
    }
  }
  if (channel.value === 'hot') {
    const code = hotTab.value === 'all' ? null : hotTab.value
    const data = await call(commands.getHotThreads(code))
    rememberHotTabs(data.tabs)
    return { items: data.items, next: null }
  }
  const refresh = cursor.page === 1 && fresh
  const data = await call(commands.getPersonalized(cursor.page, refresh))
  if (cursor.page === 1) fresh = false
  return { items: data.items, next: data.page.hasMore ? { page: cursor.page + 1, tag: '', at: 0 } : null }
}

/** 服务端返回的一整批可能全是推广卡。最多再取两批，避免空页导致持续请求。 */
async function fetchPage(cursor: Cursor): Promise<Page> {
  const epoch = session.epoch
  let batch = await fetchBatch(cursor)
  for (let i = 0; i < 2 && batch.next && !batch.items.length && session.epoch === epoch; i++) {
    if (channel.value === 'following' && batch.next.tag === cursor.tag && batch.next.at === cursor.at) break
    cursor = batch.next
    batch = await fetchBatch(cursor)
  }
  return batch.items.length ? batch : { items: [], next: null }
}

const {
  items,
  loading,
  error,
  hasMore,
  loaded,
  loadMore,
  reload: reloadList
} = usePaged<Page, FeedThread, Cursor>({
  head: () => ({ page: 1, tag: '', at: 0 }),
  fetch: fetchPage,
  next: (page) => page.next,
  items: (page) => page.items,
  key: (item) => item.id
})

const visibleItems = computed(() => items.value.filter((card) => !isThreadBlocked(card.title, card.summary)))

const state = computed(() => {
  if (loading.value || !loaded.value) return 'loading'
  if (error.value) return 'error'
  return hasMore.value ? 'more' : 'end'
})

function refreshFeed() {
  fresh = true
  void reloadList()
}

// 登录 / 退出后重新拉：推荐流与关注流从「请登录」变成真实列表
watch([() => session.ready, () => session.epoch], () => void reloadList(), { immediate: true })
watch(
  () => props.reload,
  () => refreshFeed()
)

const styleOpts = [
  { value: 'card', icon: 'cards', title: '卡片视图' },
  { value: 'divider', icon: 'dividerLines', title: '分隔线列表视图' }
]
</script>

<template>
  <div class="page">
    <div class="page-duo" :class="{ 'has-rail': !settings.rightRailCollapsed }">
      <div class="page-col">
        <div class="pv-head home-head">
          <SegmentedControl v-model="channelModel" :options="CHANNELS" />
          <div class="pv-tools">
            <IconButton icon="refresh" title="刷新当前流" :class="{ spin: loading }" @click="refreshFeed" />
            <SegmentedControl v-model="settings.feedStyle" :options="styleOpts" />
            <IconButton
              class="rail-toggle"
              :icon="settings.rightRailCollapsed ? 'sideOpen' : 'sideClose'"
              :title="settings.rightRailCollapsed ? '展开右侧栏' : '收起右侧栏'"
              @click="settings.rightRailCollapsed = !settings.rightRailCollapsed"
            />
          </div>
        </div>

        <div v-if="channel === 'hot' && hotTabs.length" class="hot-tabs" role="tablist" aria-label="热门频道">
          <button
            v-for="tab in hotTabList"
            :key="tab.code"
            class="chip hot-chip"
            :class="{ 'is-on': hotTab === tab.code }"
            type="button"
            role="tab"
            :aria-selected="hotTab === tab.code"
            @click="selectHotTab(tab.code)"
          >
            {{ tab.name }}
          </button>
        </div>

        <ThreadCard v-for="card in visibleItems" :key="card.id" :card="card" :layout="settings.feedStyle" />

        <div v-if="needLogin" class="empty feed-state">
          <Icon name="user" :size="30" />
          <b>{{ channel === 'following' ? '登录后查看你关注的用户的动态' : '登录后查看为你推荐的帖子' }}</b>
          <span>登录后可点赞、收藏和签到，发帖与回复可在实验室开启</span>
          <div class="feed-actions">
            <button class="btn btn-primary" type="button" @click="openModal('login')">登录</button>
            <button v-if="channel !== 'hot'" class="btn" type="button" @click="channelModel = 'hot'">先看看热门</button>
          </div>
        </div>
        <BlockedThreads
          v-else-if="items.length && !visibleItems.length && !error && !loading"
          :count="items.length"
          :has-more="hasMore"
          @more="loadMore"
        />
        <LoadMore v-else-if="items.length" :state="state" @more="loadMore" @retry="loadMore">
          <template #error>{{ error }}</template>
        </LoadMore>
        <div v-else-if="state === 'loading'" class="empty feed-state"><span class="spinner"></span>加载中…</div>
        <div v-else-if="state === 'error'" class="empty feed-state">
          <Icon name="info" :size="28" />
          <b>加载失败</b>
          <span>{{ error }}</span>
          <button class="btn" type="button" @click="loadMore">重试</button>
        </div>
        <div v-else class="empty feed-state"><span>这里还没有内容</span></div>
      </div>
      <aside v-if="!settings.rightRailCollapsed" class="rail-col">
        <RecentForums />
        <HotTopics />
        <HotBoard />
      </aside>
    </div>
    <BackToTop />
  </div>
</template>

<style scoped>
.home-head {
  align-items: center;
  flex-wrap: wrap;
  row-gap: 8px;
  padding-bottom: 14px;
}
.hot-tabs {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-bottom: 12px;
}
.hot-chip {
  height: 28px;
  background: transparent;
  box-shadow: inset 0 0 0 1px var(--stroke-strong);
  font-size: var(--fs-xs);
}
.hot-chip:hover {
  background: var(--bg-subtle);
  color: var(--text-1);
}
.hot-chip.is-on {
  background: var(--accent-soft);
  color: var(--accent);
  box-shadow: inset 0 0 0 1px var(--accent-border);
}
.feed-state {
  min-height: 320px;
  gap: 10px;
  font-size: var(--fs-sm);
}
.feed-state b {
  font-size: var(--fs-md);
  color: var(--text-1);
}
.feed-state span:not(.spinner) {
  color: var(--text-3);
}
.feed-actions {
  display: flex;
  gap: 8px;
  margin-top: 6px;
}
</style>
