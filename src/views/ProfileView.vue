<script setup lang="ts">
/* 「我的」/ 用户主页：资料头 + 页签（对照 Oolong 的用户主页：主题 / 回复 + 关注按钮）。
   本人多两个页签：收藏（收藏列表接口）和浏览历史（只存本机）。
   回复列表只有本人可见（查别人是空列表），所以他人主页不给「回复」页签。
   每个页签是一条独立的路由（KeepAlive 一个路由一个实例），这里只管当前页签的那一份列表。
   列表的形态照搬 Oolong `UserPostPage`：主题用普通的帖子卡片（UserThread → FeedCard）；
   回复按帖分组（UserRepliesItem）——卡片头是被回复帖的楼主，下面是这个用户在该帖里的每条回复，
   底部一条原帖标题。 */
import { computed, onMounted, ref, shallowRef, watch, type PropType } from 'vue'
import Icon from '../components/ui/Icon.vue'
import Avatar from '../components/ui/Avatar.vue'
import BackToTop from '../components/ui/BackToTop.vue'
import LevelBadge from '../components/ui/LevelBadge.vue'
import SegmentedControl from '../components/ui/SegmentedControl.vue'
import LoadMore from '../components/ui/LoadMore.vue'
import MediaGrid from '../components/post/MediaGrid.vue'
import ThreadCard from '../components/post/ThreadCard.vue'
import { call, errorMessage } from '../lib/api'
import {
  commands,
  type FollowedForum,
  type FollowedForumsPage,
  type StoredThread,
  type StoredThreadsPage,
  type UserBrief,
  type UserContentItem,
  type UserContentPage,
  type UserHome
} from '../bindings'
import { avatarUrl, formatCount, timeAgo } from '../lib/format'
import { cardFromUserThread, type ThreadCard as ThreadCardModel } from '../lib/models'
import { usePaged } from '../composables/usePaged'
import {
  clearHistory,
  forumOf,
  history,
  rememberForum,
  rememberThread,
  rememberUser,
  userOf,
  type ForumRef
} from '../stores/library'
import { session } from '../stores/session'
import { createTab, navigate, openSide, openThread, openUser, ws, type Pane, type Route } from '../stores/workspace.ts'
import { openModal, toast } from '../stores/ui'
import { settings } from '../stores/settings.ts'

type Tab = 'threads' | 'posts' | 'forums' | 'favorites' | 'history'
/** 回复列表每页条数（主题帖列表的条数由服务端定）。 */
const POSTS_SIZE = 20
/** 收藏列表每页条数（对照 Oolong `STORE_PAGE_SIZE`）。 */
const STORE_SIZE = 20

const props = defineProps({
  tabId: String,
  route: { type: Object as PropType<Route>, required: true },
  pane: String as PropType<Pane>,
  reload: Number
})

const routeUid = computed(() => props.route.userId ?? 0)
const selfUid = computed(() => session.user?.uid ?? 0)
/** 看的是不是本人：没带 userId，或者带的就是自己的 uid。 */
const isSelf = computed(() => !routeUid.value || routeUid.value === selfUid.value)
const uid = computed(() => (isSelf.value ? selfUid.value : routeUid.value))

const tabs = computed(() => [
  { value: 'threads', label: '主题' },
  ...(isSelf.value ? [{ value: 'posts', label: '回复' }] : []),
  { value: 'forums', label: home.value?.forumCount ? `关注的吧 (${home.value.forumCount})` : '关注的吧' },
  ...(isSelf.value
    ? [
        { value: 'favorites', label: '收藏' },
        { value: 'history', label: '浏览历史' }
      ]
    : [])
])
const tab = computed<Tab>(() => {
  const value = props.route.tab
  return tabs.value.some((item) => item.value === value) ? (value as Tab) : 'threads'
})
const tabModel = computed({
  get: () => tab.value,
  set: (value: string) =>
    navigate(
      { view: 'profile', userId: routeUid.value || undefined, tab: value },
      { tabId: props.tabId, replace: true }
    )
})

/* ---------- 资料头 ---------- */
const home = shallowRef<UserHome | null>(null)
const homeError = ref('')
const following = ref(false)

const name = computed(
  () => home.value?.nickName || home.value?.name || userOf(uid.value)?.name || session.user?.name || ''
)
const portrait = computed(() => home.value?.portrait || session.user?.portrait || userOf(uid.value)?.portrait || '')

const stats = computed(() => {
  const h = home.value
  return [
    { k: '关注', v: h?.followCount ?? 0, list: 'follows' as const },
    { k: '粉丝', v: h?.fanCount ?? 0, list: 'fans' as const },
    { k: '主题', v: h?.threadCount ?? 0, list: null },
    { k: '获赞', v: h?.agreeCount ?? 0, list: null }
  ]
})

function openUserList(kind: 'follows' | 'fans', expectedCount: number): void {
  if (!uid.value) return
  openModal('userList', { uid: uid.value, userName: name.value, kind, expectedCount, isSelf: isSelf.value })
}

function openBlack(): void {
  if (!session.user) {
    openModal('login')
    return
  }
  if (!uid.value) return
  openModal('blackUser', { uid: uid.value, userName: name.value })
}
const meta = computed(() => {
  const h = home.value
  if (!h) return ''
  return [h.tbAge ? `贴吧龄 ${h.tbAge}` : '', settings.showUserId ? h.ipLocation : ''].filter(Boolean).join(' · ')
})

async function loadHome(): Promise<void> {
  if (!uid.value) {
    home.value = null
    return
  }
  homeError.value = ''
  try {
    const data = await call(commands.getUserProfile(uid.value))
    home.value = data
    rememberUser({ id: data.id, name: data.nickName || data.name, portrait: data.portrait })
  } catch (err) {
    homeError.value = errorMessage(err)
  }
}

async function toggleFollow() {
  if (!session.user) {
    openModal('login')
    return
  }
  const target = home.value
  if (!target || following.value) return
  const on = !target.followed
  following.value = true
  // 乐观更新：失败再回滚
  target.followed = on
  try {
    await call(on ? commands.followUser(target.portrait) : commands.unfollowUser(target.portrait))
    toast(on ? `已关注 ${name.value}` : `已取消关注 ${name.value}`, { icon: on ? 'checkCircle' : 'info' })
  } catch (err) {
    target.followed = !on
    toast(errorMessage(err), { icon: 'info' })
  } finally {
    following.value = false
  }
}

/* ---------- 列表 ---------- */
/** 列表里的一项：主题卡片 / 按帖分组的回复 / 收藏 / 浏览历史。 */
type Entry =
  | { kind: 'thread'; key: string; card: ThreadCardModel }
  | { kind: 'replies'; key: string; group: ReplyGroup }
  | { kind: 'forum'; key: string; forum: FollowedForum }
  | { kind: 'stored'; key: string; row: StoredRow }
  | { kind: 'history'; key: string; row: HistoryRow }

/** 「回复」里按帖分的一组（对照 Oolong `UserReplies`）：这个用户在某个帖里的各条回复。 */
interface ReplyGroup {
  tid: number
  title: string
  /** 被回复帖的楼主。 */
  author: UserBrief | null
  replies: ReplyItem[]
}

/** 一条回复（对照 Oolong `UserReply`）。 */
interface ReplyItem {
  pid: number
  text: string
  images: string[]
  originImages: string[]
  /** 是楼中楼，不是一层楼。 */
  isSubPost: boolean
  /** 发出时间（Unix 秒）。 */
  time: number
}

interface StoredRow {
  tid: number
  title: string
  forumName: string
  authorName: string
  authorPortrait: string
  /** 还没看过的新回复数。 */
  fresh: number
  /** 原帖已被删除。 */
  gone: boolean
}

interface HistoryRow {
  tid: number
  title: string
  forum: ForumRef | undefined
  /** 最后一次看的时间（Unix 秒）。 */
  at: number
}

/** 条目所在的吧：服务端对部分吧只给占位名「?」，这种不进缓存，显示时用已知的吧名。 */
function forumRef(item: UserContentItem): ForumRef {
  const known = forumOf(item.forumId)
  const placeholder = !item.forumName || item.forumName === '?'
  const forum = {
    id: item.forumId,
    name: placeholder ? (known?.name ?? item.forumName) : item.forumName,
    avatar: known?.avatar ?? ''
  }
  if (!placeholder) rememberForum(forum)
  return forum
}

function threadEntries(page: UserContentPage): Entry[] {
  return page.items.map((item) => ({
    kind: 'thread',
    key: `t:${item.threadId}`,
    card: cardFromUserThread(item, forumRef(item))
  }))
}

/** 协议里同一帖的回复是连着的条目：相邻且同帖的并成一组。 */
function replyEntries(page: UserContentPage): Entry[] {
  const groups: ReplyGroup[] = []
  for (const item of page.items) {
    const reply: ReplyItem = {
      pid: item.postId,
      text: item.text,
      images: item.images,
      originImages: item.originImages.length ? item.originImages : item.images,
      isSubPost: item.isSubPost,
      time: item.createTime
    }
    const last = groups[groups.length - 1]
    if (last && last.tid === item.threadId) last.replies.push(reply)
    else {
      groups.push({
        tid: item.threadId,
        title: item.title || '（无标题）',
        author: item.author,
        replies: [reply]
      })
    }
  }
  return groups.map((group) => ({ kind: 'replies', key: `r:${group.tid}:${group.replies[0]?.pid ?? 0}`, group }))
}

function storedEntries(page: StoredThreadsPage): Entry[] {
  const toEntry = (item: StoredThread): Entry => ({
    kind: 'stored',
    key: `s:${item.threadId}`,
    row: {
      tid: item.threadId,
      title: item.title || '（无标题）',
      forumName: item.forumName,
      authorName: item.author.nameShow || item.author.name,
      authorPortrait: item.author.portrait,
      fresh: item.newPostCount,
      gone: item.isDeleted
    }
  })
  return page.items.map(toEntry)
}

const isStored = computed(() => tab.value === 'favorites')
const isPosts = computed(() => tab.value === 'posts')
const isForums = computed(() => tab.value === 'forums')
const forumsNeedLogin = computed(() => isForums.value && session.ready && !session.user)
// 游客没有「我的」，查看他人「关注的吧」也需登录
const active = computed(() => uid.value > 0 && tab.value !== 'history' && !forumsNeedLogin.value)

const {
  items,
  loading,
  error,
  hasMore,
  loaded,
  loadMore,
  reload: reloadList
} = usePaged<UserContentPage | StoredThreadsPage | FollowedForumsPage, Entry, number>({
  head: () => 1,
  fetch: async (cursor) => {
    if (isStored.value) return call(commands.getStoredThreads((cursor - 1) * STORE_SIZE, STORE_SIZE))
    if (isPosts.value) return call(commands.getUserPosts(uid.value, cursor, POSTS_SIZE))
    if (isForums.value) return call(commands.getFollowForums(cursor, 50, uid.value))
    return call(commands.getUserThreads(uid.value, cursor))
  },
  // 主题 / 回复列表没有分页字段，空页即到底；收藏列表一页不满即是最后一页；关注的吧用 hasMore
  next: (page, cursor) =>
    isStored.value
      ? (page as StoredThreadsPage).items.length < STORE_SIZE
        ? null
        : cursor + 1
      : isForums.value
        ? (page as FollowedForumsPage).hasMore
          ? cursor + 1
          : null
        : (page as UserContentPage).items.length
          ? cursor + 1
          : null,
  items: (page) =>
    isStored.value
      ? storedEntries(page as StoredThreadsPage)
      : isPosts.value
        ? replyEntries(page as UserContentPage)
        : isForums.value
          ? (page as FollowedForumsPage).forums.map((forum) => ({
              kind: 'forum' as const,
              key: `f:${forum.fid}`,
              forum
            }))
          : threadEntries(page as UserContentPage),
  key: (entry) => entry.key
})

/** 翻页处可能把同一帖的回复切成两组：拼回去。 */
const entries = computed<Entry[]>(() => {
  const out: Entry[] = []
  for (const entry of items.value) {
    const prev = out[out.length - 1]
    if (entry.kind === 'replies' && prev?.kind === 'replies' && prev.group.tid === entry.group.tid) {
      const merged: ReplyGroup = { ...prev.group, replies: [...prev.group.replies, ...entry.group.replies] }
      out[out.length - 1] = { kind: 'replies', key: prev.key, group: merged }
    } else {
      out.push(entry)
    }
  }
  return out
})

const historyEntries = computed<Entry[]>(() =>
  history.value.map((entry) => ({
    kind: 'history',
    key: `h:${entry.tid}`,
    row: { tid: entry.tid, title: entry.title || '（无标题）', forum: forumOf(entry.forumId), at: entry.at }
  }))
)

const rows = computed<Entry[]>(() => (tab.value === 'history' ? historyEntries.value : entries.value))

const state = computed(() => {
  if (!active.value && tab.value !== 'history') return 'idle'
  if (loading.value || !loaded.value) return 'loading'
  if (error.value) return 'error'
  return hasMore.value ? 'more' : 'end'
})

const emptyText = computed(() => {
  if (homeError.value && !loaded.value) return `资料和列表都没加载出来：${homeError.value}`
  switch (tab.value) {
    case 'posts':
      return '还没有回复过'
    case 'forums':
      return '还没有关注任何贴吧'
    case 'favorites':
      return '还没有收藏帖子'
    case 'history':
      return settings.incognito ? '无痕模式下不记录浏览历史' : '暂无浏览历史'
    default:
      return '还没有发过主题帖'
  }
})

async function reset(): Promise<void> {
  await Promise.all([loadHome(), active.value ? reloadList() : Promise.resolve()])
}

onMounted(() => void reset())
watch(
  () => props.reload,
  () => void reset()
)
// 登录 / 退出后重新拉
watch(
  () => session.epoch,
  () => void reset()
)

/* ---------- 打开 ---------- */
/** 怎么打开：Ctrl 点开新标签页，Shift / 中键开到另一侧窗格；键盘进来就是原地打开。 */
interface OpenWhere {
  ctrl: boolean
  shift: boolean
  middle: boolean
}
const IN_PLACE: OpenWhere = { ctrl: false, shift: false, middle: false }
function where(e: MouseEvent): OpenWhere {
  return { ctrl: e.ctrlKey || e.metaKey, shift: e.shiftKey, middle: e.button === 1 }
}

function openStored(row: StoredRow, target: OpenWhere = IN_PLACE): void {
  if (row.gone) return
  rememberThread(row.tid, row.title)
  openThread(row.tid, target)
}

function openHistory(row: HistoryRow, target: OpenWhere = IN_PLACE): void {
  rememberThread(row.tid, row.title, row.forum?.id)
  openThread(row.tid, target)
}

function openForum(forum: FollowedForum, target: OpenWhere = IN_PLACE): void {
  rememberForum({ id: forum.fid, name: forum.fname, avatar: forumOf(forum.fid)?.avatar ?? '' })
  const route: Route = { view: 'bar', forumId: forum.fid, forumName: forum.fname }
  if (target.ctrl) createTab(ws.focused, route, { activate: true })
  else if (target.shift || target.middle) openSide(route)
  else navigate(route)
}

function authorName(author: UserBrief | null): string {
  return author?.nickName || author?.name || '用户'
}

/** 回复分组卡片头：被回复帖的楼主，点进他的主页。 */
function openAuthor(author: UserBrief | null): void {
  if (author?.id) openUser(author.id, authorName(author), author.portrait)
}

/** 分组卡片底部的原帖标题条。 */
function openOrigin(group: ReplyGroup, target: OpenWhere = IN_PLACE): void {
  rememberThread(group.tid, group.title)
  openThread(group.tid, target)
}

/**
 * 点一条回复：进帖并定位到那一层。
 * 楼中楼条目对照 Oolong `SubPostsKey(loadFromSubPost)`：先用它的 id 问出所在的楼层
 * （`is_comment` 查询的返回里带父楼层），再进帖定位并打开那层的楼中楼面板。
 */
async function openReply(group: ReplyGroup, reply: ReplyItem, target: OpenWhere = IN_PLACE): Promise<void> {
  rememberThread(group.tid, group.title)
  if (!reply.isSubPost) {
    openThread(group.tid, { ...target, postId: reply.pid })
    return
  }
  try {
    const page = await call(commands.getComments(group.tid, reply.pid, 1, true, 'asc'))
    openThread(group.tid, { ...target, postId: page.floor.id, commentId: reply.pid })
  } catch {
    // 所在的楼层已被删除（服务端回 floor not exist）：退回到打开原帖
    toast('这条回复所在的楼层已不存在，打开原帖', { icon: 'info' })
    openThread(group.tid, target)
  }
}

async function onClearHistory() {
  clearHistory()
  toast('已清空浏览历史', { icon: 'checkCircle' })
}
</script>

<template>
  <div class="page">
    <div class="page-duo">
      <div class="page-col">
        <!-- 游客的「我的」 -->
        <div v-if="!uid" class="empty pf-state">
          <Icon name="user" :size="30" />
          <b>登录后查看你的主页</b>
          <span>主题、回复、收藏和浏览记录都在这里</span>
          <button class="btn btn-primary" type="button" @click="openModal('login')">登录</button>
        </div>

        <template v-else>
          <header class="pf">
            <Avatar :src="avatarUrl(portrait)" :name="name" :size="76" :radius="38" />
            <div class="grow">
              <div class="pf-name">
                <h1 class="selectable">{{ name || '…' }}</h1>
                <LevelBadge v-if="home" :level="home.levelId" :title="home.levelName" />
                <span v-if="home?.bazhuTitle" class="badge pf-badge">{{ home.bazhuTitle }}</span>
                <span v-if="home?.godField" class="badge badge-good pf-badge">{{ home.godField }}大神</span>
                <span v-if="settings.showUserId && home" class="pf-id selectable">
                  UID {{ home.id }}<template v-if="home.tiebaUid"> · 贴吧号 {{ home.tiebaUid }}</template>
                </span>
              </div>
              <p v-if="home?.intro" class="pf-bio">{{ home.intro }}</p>
              <div class="pf-stats">
                <template v-for="s in stats" :key="s.k">
                  <button
                    v-if="s.list"
                    class="pf-stat-btn"
                    type="button"
                    :disabled="!home"
                    @click="openUserList(s.list, s.v)"
                  >
                    <b class="num">{{ formatCount(s.v) }}</b>{{ s.k }}
                  </button>
                  <span v-else
                    ><b class="num">{{ formatCount(s.v) }}</b
                    >{{ s.k }}</span
                  >
                </template>
                <span v-if="meta" class="pf-meta">{{ meta }}</span>
              </div>
              <p v-if="homeError" class="pf-err">{{ homeError }}</p>
            </div>
            <div v-if="isSelf" class="pf-cta">
              <button class="btn" type="button" @click="openModal('account')">
                <Icon name="user" :size="15" />账号
              </button>
            </div>
            <div v-else class="pf-cta">
              <button
                class="btn"
                :class="{ 'btn-primary': !home?.followed }"
                type="button"
                :disabled="following || !home"
                @click="toggleFollow"
              >
                <Icon :name="home?.followed ? 'check' : 'plus'" :size="15" />{{ home?.followed ? '已关注' : '关注' }}
              </button>
              <button class="btn" type="button" :disabled="!home" title="拉黑管理" @click="openBlack">
                <Icon name="prohibited" :size="15" />拉黑
              </button>
            </div>
          </header>

          <div class="sticky-bar pf-tabs">
            <SegmentedControl v-model="tabModel" :options="tabs" />
            <span class="spacer" />
            <button
              v-if="tab === 'history' && rows.length"
              class="btn btn-ghost btn-xs"
              type="button"
              @click="onClearHistory"
            >
              清空历史
            </button>
          </div>

          <template v-for="entry in rows" :key="entry.key">
            <!-- 主题：和首页一样的帖子卡片 -->
            <ThreadCard v-if="entry.kind === 'thread'" :card="entry.card" />

            <!-- 回复：按帖分组 -->
            <article v-else-if="entry.kind === 'replies'" class="rg" :data-tid="entry.group.tid">
              <button class="rg-author" type="button" title="查看用户" @click="openAuthor(entry.group.author)">
                <Avatar
                  :src="avatarUrl(entry.group.author?.portrait ?? '')"
                  :name="authorName(entry.group.author)"
                  :size="36"
                  :radius="18"
                />
                <b>{{ authorName(entry.group.author) }}</b>
              </button>
              <div
                v-for="reply in entry.group.replies"
                :key="reply.pid"
                class="rg-reply"
                role="button"
                tabindex="0"
                :data-pid="reply.pid"
                :data-sub="reply.isSubPost ? 1 : 0"
                :title="reply.isSubPost ? '楼中楼' : '定位到这一层'"
                @click="openReply(entry.group, reply, where($event))"
                @auxclick.middle.prevent="openReply(entry.group, reply, where($event))"
                @keydown.enter="openReply(entry.group, reply)"
              >
                <p v-if="reply.text" class="rg-text">{{ reply.text }}</p>
                <MediaGrid
                  v-if="reply.images.length && !settings.noImageMode"
                  class="rg-media"
                  :images="reply.images"
                  :full-images="reply.originImages"
                  compact
                />
                <span class="rg-time">{{ timeAgo(reply.time) }}</span>
              </div>
              <button class="rg-origin" type="button" title="查看原帖" @click="openOrigin(entry.group, where($event))">
                <Icon name="messageThread" :size="14" />{{ entry.group.title }}
              </button>
            </article>

            <!-- 关注的吧 -->
            <article
              v-else-if="entry.kind === 'forum'"
              class="row"
              role="button"
              tabindex="0"
              @click="openForum(entry.forum, where($event))"
              @auxclick.middle.prevent="openForum(entry.forum, where($event))"
              @keydown.enter="openForum(entry.forum)"
            >
              <Avatar :src="forumOf(entry.forum.fid)?.avatar ?? ''" :name="entry.forum.fname" :size="44" :radius="12" />
              <div class="grow">
                <div class="row-title">{{ entry.forum.fname }}吧</div>
                <div class="row-sub num">Lv.{{ entry.forum.level }} · 经验 {{ formatCount(entry.forum.exp) }}</div>
              </div>
              <Icon name="chevronRight" :size="16" class="row-chev" />
            </article>

            <!-- 收藏 -->
            <article
              v-else-if="entry.kind === 'stored'"
              class="row"
              :class="{ 'is-gone': entry.row.gone }"
              role="button"
              tabindex="0"
              @click="openStored(entry.row, where($event))"
              @auxclick.middle.prevent="openStored(entry.row, where($event))"
              @keydown.enter="openStored(entry.row)"
            >
              <Avatar :src="avatarUrl(entry.row.authorPortrait)" :name="entry.row.authorName" :size="44" :radius="22" />
              <div class="grow">
                <div class="row-title">
                  {{ entry.row.title }}
                  <span v-if="entry.row.fresh > 0" class="badge badge-hot">{{ entry.row.fresh }} 条新回复</span>
                  <span v-if="entry.row.gone" class="badge">原帖已删除</span>
                </div>
                <div class="row-sub">{{ entry.row.forumName }} · 楼主 {{ entry.row.authorName }}</div>
              </div>
              <Icon name="chevronRight" :size="16" class="row-chev" />
            </article>

            <!-- 浏览历史 -->
            <article
              v-else
              class="row"
              role="button"
              tabindex="0"
              @click="openHistory(entry.row, where($event))"
              @auxclick.middle.prevent="openHistory(entry.row, where($event))"
              @keydown.enter="openHistory(entry.row)"
            >
              <Avatar
                :src="entry.row.forum?.avatar ?? ''"
                :name="entry.row.forum?.name ?? '吧'"
                :size="44"
                :radius="10"
              />
              <div class="grow">
                <div class="row-title">{{ entry.row.title }}</div>
                <div class="row-sub">
                  {{ entry.row.forum?.name ? `${entry.row.forum.name} · ` : '' }}浏览于 {{ timeAgo(entry.row.at) }}
                </div>
              </div>
              <Icon name="chevronRight" :size="16" class="row-chev" />
            </article>
          </template>

          <div v-if="forumsNeedLogin" class="empty pf-state">
            <Icon name="user" :size="28" />
            <b>登录后查看关注的贴吧</b>
            <button class="btn btn-primary" type="button" @click="openModal('login')">登录</button>
          </div>
          <LoadMore v-else-if="rows.length && tab !== 'history'" :state="state" @more="loadMore" @retry="loadMore">
            <template #error>{{ error }}</template>
          </LoadMore>
          <div v-else-if="state === 'loading' && !rows.length" class="empty pf-state">
            <span class="spinner"></span>加载中…
          </div>
          <div v-else-if="state === 'error' && !rows.length" class="empty pf-state">
            <Icon name="info" :size="28" />
            <b>加载失败</b>
            <span>{{ error }}</span>
            <button class="btn" type="button" @click="loadMore">重试</button>
          </div>
          <div v-else-if="!rows.length && (state === 'end' || tab === 'history')" class="empty pf-state">
            <Icon
              :name="
                tab === 'favorites'
                  ? 'favorite'
                  : tab === 'history'
                    ? 'history'
                    : tab === 'forums'
                      ? 'navForums'
                      : 'comment'
              "
              :size="32"
            />{{ emptyText }}
          </div>
        </template>
      </div>
    </div>
    <BackToTop />
  </div>
</template>

<style scoped>
.pf {
  display: flex;
  align-items: flex-start;
  gap: 18px;
  padding: 26px 0 18px;
}
.grow {
  flex: 1;
  min-width: 0;
}
.pf-name {
  display: flex;
  align-items: baseline;
  gap: 10px;
  flex-wrap: wrap;
}
.pf-name h1 {
  font-size: var(--fs-2xl);
  font-weight: 700;
}
.pf-id {
  font-size: var(--fs-sm);
  color: var(--text-3);
}
.pf-bio {
  margin-top: 4px;
  font-size: var(--fs-sm);
  color: var(--text-2);
}
.pf-stats {
  display: flex;
  flex-wrap: wrap;
  gap: 16px;
  margin-top: 10px;
  font-size: var(--fs-xs);
  color: var(--text-3);
}
.pf-stats b {
  color: var(--text-1);
  font-weight: 700;
  margin-right: 3px;
}
.pf-stat-btn {
  display: inline-flex;
  align-items: baseline;
  padding: 0;
  border: 0;
  background: none;
  font: inherit;
  color: inherit;
  cursor: pointer;
}
.pf-stat-btn:hover,
.pf-stat-btn:hover b {
  color: var(--accent);
}
.pf-stat-btn:disabled {
  cursor: default;
}
.pf-meta {
  margin-left: 6px;
}
.pf-err {
  margin-top: 6px;
  font-size: var(--fs-xs);
  color: var(--danger, #d13438);
}
.pf-cta {
  display: flex;
  gap: 6px;
  flex-shrink: 0;
}
.pf-state {
  min-height: 280px;
  gap: 10px;
  font-size: var(--fs-sm);
}
.pf-state b {
  font-size: var(--fs-md);
  color: var(--text-1);
}

/* 回复分组卡片（对照 Oolong UserRepliesItem） */
.rg {
  padding: 12px 0;
  border-bottom: 1px solid var(--stroke);
}
.rg-author {
  display: inline-flex;
  align-items: center;
  gap: 10px;
  padding: 0;
  border: 0;
  background: none;
  font: inherit;
  color: inherit;
  cursor: pointer;
}
.rg-author b {
  font-size: var(--fs-sm);
  font-weight: 600;
}
.rg-author:hover b {
  color: var(--accent);
}
.rg-reply {
  margin-left: 46px;
  padding: 8px 10px;
  border-radius: var(--radius-md);
  cursor: pointer;
}
.rg-reply:hover {
  background: var(--bg-subtle);
}
.rg-text {
  font-size: var(--fs-sm);
  line-height: 1.6;
  color: var(--text-1);
}
.rg-media {
  margin-top: 6px;
}
.rg-time {
  display: block;
  margin-top: 4px;
  font-size: var(--fs-2xs);
  color: var(--text-3);
}
.rg-origin {
  display: flex;
  align-items: center;
  gap: 6px;
  width: calc(100% - 46px);
  margin-left: 46px;
  margin-top: 4px;
  padding: 8px 12px;
  border: 0;
  border-radius: var(--radius-sm);
  background: var(--bg-sunken);
  color: var(--text-2);
  font: inherit;
  font-size: var(--fs-sm);
  text-align: left;
  cursor: pointer;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.rg-origin:hover {
  color: var(--accent);
}

/* 收藏 / 浏览历史 */
.row {
  display: flex;
  align-items: flex-start;
  gap: 12px;
  padding: 12px 0;
  border-bottom: 1px solid var(--stroke);
  cursor: pointer;
}
.row:hover .row-title {
  color: var(--accent);
}
.row.is-gone {
  opacity: 0.6;
  cursor: default;
}
.row-title {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: var(--fs-sm);
  font-weight: 600;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.row-sub {
  margin-top: 2px;
  font-size: var(--fs-xs);
  color: var(--text-3);
}
.row-chev {
  color: var(--text-4);
  flex-shrink: 0;
  margin-top: 14px;
}
</style>
