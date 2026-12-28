<script setup lang="ts">
/* 「我的」/ 用户主页：资料头 + 页签（对照 Oolong 的用户主页：主题 / 回复 + 关注按钮）。
   本人可从快捷入口进入阅读中心，复用收藏与本地进度。
   回复列表只有本人可见（查别人是空列表），所以他人主页不给「回复」页签。
   每个页签是一条独立的路由（KeepAlive 一个路由一个实例），这里只管当前页签的那一份列表。
   列表的形态照搬 Oolong `UserPostPage`：主题用普通的帖子卡片（UserThread → FeedCard）；
   回复按帖分组（UserRepliesItem）——卡片头是被回复帖的楼主，下面是这个用户在该帖里的每条回复，
   底部一条原帖标题。 */
import { computed, onMounted, ref, shallowRef, watch, type PropType } from 'vue'
import { t } from '../lib/i18n.ts'
import Icon from '../components/ui/Icon.vue'
import Avatar from '../components/ui/Avatar.vue'
import ListFilter from '../components/ui/ListFilter.vue'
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
  type UserBrief,
  type UserContentItem,
  type UserContentPage,
  type UserHome
} from '../bindings'
import { avatarUrl, formatCount, forumLabel, timeAgo } from '../lib/format'
import { cardFromUserThread, type ThreadCard as ThreadCardModel } from '../lib/models'
import { usePaged } from '../composables/usePaged'
import { forumOf, rememberForum, rememberThread, rememberUser, userOf, type ForumRef } from '../stores/library'
import { session } from '../stores/session'
import {
  navigate,
  openForumByPreference,
  openThread,
  openUser,
  threadClick,
  type Pane,
  type Route
} from '../stores/workspace.ts'
import { openModal, toast } from '../stores/ui'
import { settings } from '../stores/settings.ts'

type Tab = 'threads' | 'posts' | 'forums'
/** 回复列表每页条数（主题帖列表的条数由服务端定）。 */
const POSTS_SIZE = 20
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
  { value: 'threads', label: t('主题', 'Threads') },
  ...(isSelf.value ? [{ value: 'posts', label: t('回复', 'Replies') }] : []),
  { value: 'forums', label: t('关注的吧', 'Forums') }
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

const self = computed(() => (isSelf.value ? session.user : null))
const name = computed(
  () =>
    home.value?.nickName ||
    home.value?.name ||
    userOf(uid.value)?.name ||
    self.value?.name ||
    (homeError.value ? t('用户 ', 'User ') + uid.value : '…')
)
const portrait = computed(() => home.value?.portrait || userOf(uid.value)?.portrait || self.value?.portrait || '')
const details = ref(false)
function openReading(section: string) {
  navigate({ view: 'reading', section }, { tabId: props.tabId })
}
const stats = computed(() => {
  const h = home.value
  return [
    { k: t('关注', 'Following'), v: h?.followCount ?? 0, list: 'follows' as const },
    { k: t('粉丝', 'Followers'), v: h?.fanCount ?? 0, list: 'fans' as const },
    { k: t('主题', 'Threads'), v: h?.threadCount ?? 0, list: null },
    { k: t('获赞', 'Likes'), v: h?.agreeCount ?? 0, list: null }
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
  return [h.tbAge ? t(`贴吧龄 ${h.tbAge}`, `Time on Tieba: ${h.tbAge}`) : '', settings.showUserId ? h.ipLocation : '']
    .filter(Boolean)
    .join(' · ')
})

let requestId = 0
async function loadHome(): Promise<void> {
  const request = ++requestId
  const target = uid.value
  homeError.value = ''
  if (home.value?.id !== target) home.value = null
  if (!target) return
  try {
    const data = await call(commands.getUserProfile(target))
    if (request !== requestId || target !== uid.value) return
    if (data.id !== target) throw new Error(t('未能加载该用户的资料', 'Could not load this profile.'))
    home.value = data
    rememberUser({ id: data.id, name: data.nickName || data.name, portrait: data.portrait })
  } catch (err) {
    if (request === requestId && target === uid.value) homeError.value = errorMessage(err)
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
    toast(
      on
        ? t(`已关注 ${name.value}`, `Now following ${name.value}`)
        : t(`已取消关注 ${name.value}`, `Unfollowed ${name.value}`),
      { icon: on ? 'checkCircle' : 'info' }
    )
  } catch (err) {
    target.followed = !on
    toast(errorMessage(err), { icon: 'info' })
  } finally {
    following.value = false
  }
}

/* ---------- 列表 ---------- */
/** 列表里的一项：主题卡片 / 按帖分组的回复 / 关注的吧。 */
type Entry =
  | { kind: 'thread'; key: string; card: ThreadCardModel }
  | { kind: 'replies'; key: string; group: ReplyGroup }
  | { kind: 'forum'; key: string; forum: FollowedForum }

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
        title: item.title || t('（无标题）', '(Untitled)'),
        author: item.author,
        replies: [reply]
      })
    }
  }
  return groups.map((group) => ({ kind: 'replies', key: `r:${group.tid}:${group.replies[0]?.pid ?? 0}`, group }))
}

const isPosts = computed(() => tab.value === 'posts')
const isForums = computed(() => tab.value === 'forums')
const forumsNeedLogin = computed(() => isForums.value && session.ready && !session.user)
// 游客没有「我的」，查看他人「关注的吧」也需登录
const active = computed(() => uid.value > 0 && !forumsNeedLogin.value)

const {
  items,
  loading,
  error,
  hasMore,
  loaded,
  loadMore,
  reload: reloadList
} = usePaged<UserContentPage | FollowedForumsPage, Entry, number>({
  head: () => 1,
  fetch: async (cursor) => {
    if (isPosts.value) return call(commands.getUserPosts(uid.value, cursor, POSTS_SIZE))
    if (isForums.value) return call(commands.getFollowForums(cursor, 50, uid.value))
    return call(commands.getUserThreads(uid.value, cursor))
  },
  // 主题 / 回复列表没有分页字段，空页即到底；关注的吧用 hasMore
  next: (page, cursor) =>
    isForums.value
      ? (page as FollowedForumsPage).hasMore
        ? cursor + 1
        : null
      : (page as UserContentPage).items.length
        ? cursor + 1
        : null,
  items: (page) =>
    isPosts.value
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

const filter = ref('')
const query = computed(() => filter.value.trim().toLowerCase())
const rows = computed(() => {
  const q = query.value
  if (!q) return entries.value
  return entries.value.filter((entry) => {
    if (entry.kind === 'thread')
      return [entry.card.title, entry.card.summary, entry.card.forum.name + '吧'].some((text) =>
        text.toLowerCase().includes(q)
      )
    if (entry.kind === 'forum') return (entry.forum.fname + '吧').toLowerCase().includes(q)
    return (
      entry.group.title.toLowerCase().includes(q) ||
      entry.group.replies.some((row) => row.text.toLowerCase().includes(q))
    )
  })
})

const state = computed(() => {
  if (!active.value) return 'idle'
  if (loading.value || !loaded.value) return 'loading'
  if (error.value) return 'error'
  return hasMore.value ? 'more' : 'end'
})

const emptyText = computed(() => {
  if (homeError.value && !loaded.value)
    return t(`资料和列表都没加载出来：${homeError.value}`, `Could not load profile or list: ${homeError.value}`)
  switch (tab.value) {
    case 'posts':
      return t('还没有回复过', 'No replies yet')
    case 'forums':
      return t('还没有关注任何贴吧', 'No forums followed yet')
    default:
      return t('还没有发过主题帖', 'No threads yet')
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
  () => {
    filter.value = ''
    details.value = false
    home.value = null
    void reset()
  }
)

/* ---------- 打开 ---------- */
function where(event: MouseEvent | KeyboardEvent) {
  return { ...threadClick(event), pane: props.pane }
}

function openForum(forum: FollowedForum, event: MouseEvent | KeyboardEvent): void {
  openForumByPreference({ id: forum.fid, name: forum.fname, avatar: forumOf(forum.fid)?.avatar ?? '' }, where(event))
}

function authorName(author: UserBrief | null): string {
  return author?.nickName || author?.name || t('用户', 'User')
}

/** 回复分组卡片头：被回复帖的楼主，点进他的主页。 */
function openAuthor(author: UserBrief | null, event: MouseEvent): void {
  if (author?.id) openUser(author.id, authorName(author), author.portrait, where(event))
}

/** 分组卡片底部的原帖标题条。 */
function openOrigin(group: ReplyGroup, event: MouseEvent): void {
  rememberThread(group.tid, group.title)
  openThread(group.tid, where(event))
}

/** 先打开目标窗格，父楼层由帖子页解析，避免等待时切换标签造成落点错误。 */
function openReply(group: ReplyGroup, reply: ReplyItem, event: MouseEvent | KeyboardEvent): void {
  rememberThread(group.tid, group.title)
  openThread(group.tid, { ...where(event), ...(reply.isSubPost ? { commentId: reply.pid } : { postId: reply.pid }) })
}
</script>

<template>
  <div class="page">
    <div class="page-duo">
      <div class="page-col">
        <!-- 游客的「我的」 -->
        <div v-if="!uid" class="empty pf-state">
          <Icon name="user" :size="30" />
          <b>{{ t('登录后查看你的主页', 'Log in to see your profile.') }}</b>
          <span>{{
            t(
              '登录后查看主题、回复和收藏，游客也可以继续阅读',
              'Log in to see your threads, replies and favorites, or keep reading as a guest.'
            )
          }}</span>
          <button class="btn btn-primary" type="button" @click="openModal('login')">{{ t('登录', 'Log in') }}</button>
          <button type="button" class="btn btn-ghost" @click="openReading('history')">
            <Icon name="history" :size="16" />{{ t('浏览历史', 'History') }}
          </button>
        </div>

        <template v-else>
          <header class="pf" :class="{ expanded: details }">
            <Avatar class="pf-avatar" :src="avatarUrl(portrait)" :name="name" :size="76" :radius="38" />
            <div class="grow">
              <div class="pf-name">
                <h1 class="selectable">{{ name || '…' }}</h1>
                <LevelBadge v-if="home" :level="home.levelId" :title="home.levelName" />
                <span v-if="home?.bazhuTitle" class="badge pf-badge">{{ home.bazhuTitle }}</span>
                <span v-if="home?.godField" class="badge badge-good pf-badge"
                  >{{ home.godField }}{{ t('大神', ' expert') }}</span
                >
                <span v-if="settings.showUserId && home" class="pf-id selectable">
                  UID {{ home.id
                  }}<template v-if="home.tiebaUid"> · {{ t('贴吧号', 'Tieba ID') }} {{ home.tiebaUid }}</template>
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
                    <b class="num">{{ home ? formatCount(s.v) : '—' }}</b>{{ s.k }}
                  </button>
                  <span v-else
                    ><b class="num">{{ home ? formatCount(s.v) : '—' }}</b
                    >{{ s.k }}</span
                  >
                </template>
                <span v-if="meta" class="pf-meta">{{ meta }}</span>
              </div>
              <p v-if="homeError" class="pf-err">
                {{ homeError }}
                <button type="button" class="btn btn-ghost btn-xs" @click="loadHome">{{ t('重试', 'Retry') }}</button>
              </p>
            </div>
            <div v-if="isSelf" class="pf-cta">
              <button class="btn" type="button" @click="openModal('account')">
                <Icon name="user" :size="15" />{{ t('账号', 'Account') }}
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
                <Icon :name="home?.followed ? 'check' : 'plus'" :size="15" />{{
                  home?.followed ? t('已关注', 'Following') : t('关注', 'Follow')
                }}
              </button>
              <button
                class="btn"
                type="button"
                :disabled="!home"
                :title="t('拉黑管理', 'Manage blocks')"
                @click="openBlack"
              >
                <Icon name="prohibited" :size="15" />{{ t('拉黑', 'Block') }}
              </button>
            </div>
            <button
              v-if="home"
              type="button"
              class="btn btn-ghost btn-xs pf-more"
              :aria-expanded="details"
              @click="details = !details"
            >
              {{ details ? t('收起资料', 'Show less') : t('更多资料', 'Show more')
              }}<Icon :name="details ? 'chevronUp' : 'chevronDown'" :size="13" />
            </button>
          </header>
          <nav v-if="isSelf" class="pf-links" :aria-label="t('阅读快捷入口', 'Reading shortcuts')">
            <button type="button" @click="openReading('continue')">
              <Icon name="book" :size="17" />{{ t('继续阅读', 'Continue') }}
            </button>
            <button type="button" @click="openReading('favorites')">
              <Icon name="favorite" :size="17" />{{ t('我的收藏', 'Favorites') }}
            </button>
            <button type="button" @click="openReading('history')">
              <Icon name="history" :size="17" />{{ t('浏览历史', 'History') }}
            </button>
          </nav>
          <div class="sticky-bar pf-tabs">
            <SegmentedControl v-model="tabModel" :options="tabs" />
            <ListFilter
              v-if="!forumsNeedLogin && (entries.length || filter)"
              v-model="filter"
              :placeholder="
                tab === 'forums'
                  ? t('筛选已加载的吧', 'Filter loaded forums')
                  : tab === 'posts'
                    ? t('筛选已加载的回复', 'Filter loaded replies')
                    : t('筛选已加载的主题', 'Filter loaded threads')
              "
            />
          </div>

          <template v-for="entry in rows" :key="entry.key">
            <!-- 主题：和首页一样的帖子卡片 -->
            <ThreadCard v-if="entry.kind === 'thread'" :card="entry.card" :pane="pane" follow-forum-preference />

            <!-- 回复：按帖分组 -->
            <article v-else-if="entry.kind === 'replies'" class="rg" :data-tid="entry.group.tid">
              <button
                class="rg-author"
                type="button"
                :title="t('查看用户', 'View profile')"
                @click="openAuthor(entry.group.author, $event)"
                @auxclick.middle.prevent="openAuthor(entry.group.author, $event)"
              >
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
                :title="reply.isSubPost ? t('楼中楼', 'Nested reply') : t('定位到这一层', 'Go to this post')"
                @click="openReply(entry.group, reply, $event)"
                @auxclick.middle.prevent="openReply(entry.group, reply, $event)"
                @keydown.enter.self="openReply(entry.group, reply, $event)"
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
              <button
                class="rg-origin"
                type="button"
                :title="t('查看原帖', 'View original thread')"
                @click="openOrigin(entry.group, $event)"
                @auxclick.middle.prevent="openOrigin(entry.group, $event)"
              >
                <Icon name="messageThread" :size="14" />{{ entry.group.title }}
              </button>
            </article>

            <!-- 关注的吧 -->
            <article
              v-else-if="entry.kind === 'forum'"
              class="row"
              role="button"
              tabindex="0"
              @click="openForum(entry.forum, $event)"
              @auxclick.middle.prevent="openForum(entry.forum, $event)"
              @keydown.enter="openForum(entry.forum, $event)"
            >
              <Avatar :src="forumOf(entry.forum.fid)?.avatar ?? ''" :name="entry.forum.fname" :size="44" :radius="12" />
              <div class="grow">
                <div class="row-title">{{ forumLabel(entry.forum.fname) }}</div>
                <div class="row-sub num">
                  Lv.{{ entry.forum.level }} · {{ t('经验', 'XP') }} {{ formatCount(entry.forum.exp) }}
                </div>
              </div>
              <Icon name="chevronRight" :size="16" class="row-chev" />
            </article>
          </template>

          <div v-if="forumsNeedLogin" class="empty pf-state">
            <Icon name="user" :size="28" />
            <b>{{ t('登录后查看关注的贴吧', 'Log in to see followed forums.') }}</b>
            <button class="btn btn-primary" type="button" @click="openModal('login')">{{ t('登录', 'Log in') }}</button>
          </div>
          <div v-else-if="query" class="pf-results">
            <span>{{
              rows.length
                ? t(`已匹配 ${rows.length} 项`, `${rows.length} ${rows.length === 1 ? 'match' : 'matches'}`)
                : t('已加载内容中没有匹配项', 'No matches in loaded items')
            }}</span>
            <button v-if="hasMore" class="btn btn-sm" type="button" :disabled="loading" @click="loadMore">
              {{ loading ? t('加载中…', 'Loading…') : error ? t('重试', 'Retry') : t('加载更多', 'Load more') }}
            </button>
          </div>
          <LoadMore v-else-if="rows.length" :state="state" @more="loadMore" @retry="loadMore">
            <template #error>{{ error }}</template>
          </LoadMore>
          <div v-else-if="state === 'loading' && !rows.length" class="empty pf-state">
            <span class="spinner"></span>{{ t('加载中…', 'Loading…') }}
          </div>
          <div v-else-if="state === 'error' && !rows.length" class="empty pf-state">
            <Icon name="info" :size="28" />
            <b>{{ t('加载失败', 'Could not load') }}</b>
            <span>{{ error }}</span>
            <button class="btn" type="button" @click="loadMore">{{ t('重试', 'Retry') }}</button>
          </div>
          <div v-else-if="!rows.length && state === 'end'" class="empty pf-state">
            <Icon :name="tab === 'forums' ? 'navForums' : 'comment'" :size="32" />{{ emptyText }}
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

/* 关注的吧 */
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
.pf-name h1,
.pf-bio,
.pf-id,
.pf-err,
.rg-author b {
  overflow-wrap: anywhere;
}
.pf-more {
  display: none;
}
.pf-links {
  display: flex;
  border-radius: var(--radius-md);
  background: var(--bg-sunken);
  padding: var(--space-xs);
}
.pf-links button {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: var(--space-sm);
  flex: 1;
  padding: var(--space-sm) 0;
  border-radius: var(--radius-sm);
  font-size: var(--fs-sm);
  font-weight: 500;
  white-space: nowrap;
}
.pf-links button:hover {
  background: var(--bg-surface);
  box-shadow: var(--shadow-sm);
}
.pf-links :deep(.icon) {
  color: var(--accent);
}
.pf-tabs {
  justify-content: space-between;
  flex-wrap: wrap;
}
.pf-results {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: var(--space-sm);
  padding: var(--space-xl) 0;
  font-size: var(--fs-xs);
  color: var(--text-3);
}
@container pane (max-width:650px) {
  .pf {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--space-sm);
    padding: 0 0 var(--space-md);
  }
  .pf > .grow {
    display: contents;
  }
  .pf-avatar {
    width: 44px !important;
    height: 44px !important;
    font-size: var(--fs-lg) !important;
  }
  .pf-name {
    gap: var(--space-xs);
    align-items: center;
  }
  .pf-name h1 {
    font-size: var(--fs-lg);
    max-width: 100%;
  }
  .pf:not(.expanded) .pf-name h1 {
    white-space: nowrap;
    text-overflow: ellipsis;
    overflow: hidden;
  }
  .pf-cta {
    grid-area: 1/3;
    gap: var(--space-xs);
  }
  .pf-cta .btn {
    font-size: var(--fs-xs);
    padding: 0 var(--space-sm);
    height: 28px;
  }
  .pf-cta .btn :deep(.icon) {
    display: none;
  }
  .pf:not(.expanded) :is(.pf-id, .pf-bio, .pf-meta, .pf-badge) {
    display: none;
  }
  .pf-more {
    display: flex;
    grid-column: 1/-1;
    justify-self: start;
  }
  .pf-stats,
  .pf-bio,
  .pf-err {
    grid-column: 1/-1;
    margin: 0;
  }
  .pf-stats {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: var(--space-xs);
    padding-top: var(--space-xs);
  }
  .pf-stats > span:not(.pf-meta),
  .pf-stat-btn {
    display: flex;
    align-items: center;
    flex-direction: column;
  }
  .pf-meta {
    grid-column: 1/-1;
    margin: var(--space-xs) 0;
  }
  .pf-stats b {
    font-size: var(--fs-md);
    margin-right: 0;
  }
  .pf-tabs :deep(.list-filter) {
    width: 100%;
  }
  .pf-tabs :deep(.seg) {
    max-width: 100%;
    width: 100%;
  }
  .pf-tabs :deep(.seg-btn) {
    padding-inline: var(--space-xs);
    flex: 1 0 auto;
  }
  .pf-links button {
    font-size: var(--fs-xs);
    gap: var(--space-xs);
  }
  .rg-origin,
  .rg-reply {
    margin-left: 0;
    width: 100%;
  }
}
@container pane (max-width:345px) {
  .pf-links button {
    flex-direction: column;
  }
  .pf:not(.expanded) .pf-name > :not(h1) {
    display: none;
  }
}
</style>
