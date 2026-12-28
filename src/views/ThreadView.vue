<script setup lang="ts">
/* 帖子页。楼层按页拉取（每页 30 层，与网页版一致，站内链接的页码直接对应）：
   正序从第 1 页起往下翻；倒序从末页起往更早的页翻（服务端的 desc 只是把每一页倒过来排）。
   从中间进来的（站内链接带页码 / 跳楼）在顶部给「查看前面 / 后面的楼层」。 */
import {
  ref,
  reactive,
  computed,
  onMounted,
  onBeforeUnmount,
  onActivated,
  onDeactivated,
  nextTick,
  shallowRef,
  provide,
  watch,
  type PropType
} from 'vue'
import { t } from '../lib/i18n.ts'
import { galleryKey, collectImages } from '../lib/gallery.ts'
import Icon from '../components/ui/Icon.vue'
import IconButton from '../components/ui/IconButton.vue'
import Avatar from '../components/ui/Avatar.vue'
import LevelBadge from '../components/ui/LevelBadge.vue'
import ForumBadge from '../components/ui/ForumBadge.vue'
import FloorNav from '../components/thread/FloorNav.vue'
import FindText from '../components/thread/FindText.vue'
import { isImeKey } from '../lib/keyboard.ts'
import FloorItem from '../components/thread/FloorItem.vue'
import ReplyComposer from '../components/thread/ReplyComposer.vue'
import LoadMore from '../components/ui/LoadMore.vue'
import { ApiError, call, errorMessage } from '../lib/api'
import {
  commands,
  type AgreeTarget,
  type CommentPage,
  type ForumCard,
  type Post,
  type PostsPageInfo,
  type ThreadDetail,
  type ThreadMeta
} from '../bindings'
import { avatarUrl, formatCount, formatTime } from '../lib/format'
import { replyMarkdown } from '../lib/markdown.ts'
import { copyText, openExternal, threadUrl } from '../lib/external'
import type { FloorNavForum, FloorNavItem, SubReplyOptions } from '../lib/models'
import { usePaged } from '../composables/usePaged'
import {
  forumOf,
  levelOf,
  recordHistory,
  saveReadingProgress,
  recordingOwner,
  rememberForum,
  rememberThread,
  type ForumRef
} from '../stores/library.ts'
import { session } from '../stores/session'
import { settings } from '../stores/settings.ts'
import { activeTab, back, navigate, ws, type Pane, type Route } from '../stores/workspace.ts'
import { openModal, openCtx, toast, ui } from '../stores/ui.ts'

/** 每页楼层数。与网页版一致（站内链接的页码直接对应）。 */
const PAGE_SIZE = 30

const props = defineProps({
  tabId: String,
  route: { type: Object as PropType<Route>, required: true },
  pane: String as PropType<Pane>,
  reload: Number
})

const root = ref<HTMLElement | null>(null)
// 只有当前页模式提供就近返回，且上一步必须是同一标签页里的列表。
const canReturnToList = computed(() => {
  if (settings.threadOpenMode !== 'current') return false
  const tab = props.pane && activeTab(props.pane)
  if (!tab || tab.id !== props.tabId) return false
  const previous = tab.history[tab.index - 1]
  return !!previous && ['home', 'bar', 'search', 'reading', 'profile', 'forums'].includes(previous.view)
})
// 指定落点可能来自普通吧友，不能被默认的「只看楼主」过滤掉。
const opOnly = ref(!props.route.postId && !props.route.commentId && settings.defaultOpOnly)
const reverse = ref(false)
const noImg = ref(false)
const narrative = ref(settings.subpostNarrative)
/** 楼层里折叠的楼中楼是否已展开（pid → 是）。 */
const expanded = reactive<Record<number, boolean>>({})

const meta = shallowRef<ThreadMeta | null>(null)
const forum = shallowRef<ForumCard | null>(null)
const favorited = ref(false)
/** 已加载的页码里最靠上的那一页，以及它上面（正序 = 更早、倒序 = 更晚）还有没有页。 */
const firstPage = ref(1)
const hasAbove = ref(false)
const loadingAbove = ref(false)
const totalPage = ref(1)
/** 正在点赞的楼层，防连点。 */
const liking = new Set<number>()

const tid = computed(() => props.route.threadId ?? 0)
const authorName = computed(() => (meta.value ? meta.value.author.nickName || meta.value.author.userName : ''))

/** 起始页：站内链接带页码就用它；要跳到某一楼时按每页楼层数估一页。 */
let headPage = 1
let recorded = false
const visitOwner = recordingOwner.value
interface Arrival {
  postId: number
  commentId?: number
  context?: CommentPage
}
let pendingArrival: Arrival | null = null
let resetVersion = 0
const locationError = ref('')

function fetchPosts(page: number, anchor: number | null = null): Promise<ThreadDetail> {
  return call(commands.getPosts(tid.value, page, PAGE_SIZE, reverse.value ? 'desc' : 'asc', opOnly.value, true, anchor))
}

/**
 * 某一层在第几页（对照 Oolong `ThreadCursor.Anchor`）：按楼层定位的请求只取页码。
 * 服务端回的是「从这一层往后」的窗口而不是整页，直接当首页会在往上翻时漏层，
 * 所以正序、倒序都先问页码再按正常分页加载。
 */
async function locate(postId: number): Promise<number> {
  const detail = await call(commands.getPosts(tid.value, 1, PAGE_SIZE, 'asc', opOnly.value, false, postId))
  return pageNo(detail.page, detail.page.currentPage || 1)
}

/** 对照 Oolong 的 loadFromSubPost。楼中楼 id 只传给 getComments，不能当作楼层 id。 */
async function resolveArrival(): Promise<Arrival | null> {
  const { postId, commentId } = props.route
  if (postId) return { postId, commentId }
  if (!commentId) return null
  const context = await call(commands.getComments(tid.value, commentId, 1, true, 'asc'))
  if (!context.floor.id)
    throw new Error(t('未找到这条回复所在的楼层', 'Could not find the parent post for this reply.'))
  return { postId: context.floor.id, commentId, context }
}

/** 这一页实际是第几页：超出末页的请求（站内链接的页码过大）服务端会回末页的内容，按末页算。 */
function pageNo(page: PostsPageInfo, requested: number): number {
  return Math.min(page.currentPage || requested, page.totalPage || Number.POSITIVE_INFINITY)
}

/** 每页都带回主题帖和吧信息：取一份给页头、标签页、收藏状态用。 */
function adopt(detail: ThreadDetail): void {
  meta.value = detail.thread
  forum.value = detail.forum
  favorited.value = detail.thread.isFavorited
  totalPage.value = detail.page.totalPage
  rememberThread(detail.thread.id, detail.thread.title, detail.forum.id)
  rememberForum({ id: detail.forum.id, name: detail.forum.name, avatar: '' })
  ensureForumAvatar()
  if (!recorded) {
    recorded = true
    recordHistory(detail.thread.id, detail.thread.title, forumOf(detail.forum.id), visitOwner)
  }
}

const {
  items: posts,
  paused,
  retryEmpty,
  loading,
  error,
  hasMore,
  loaded,
  loadMore,
  reload: reloadList
} = usePaged<ThreadDetail, Post, number>({
  manualOnEmpty: true,
  head: () => headPage,
  fetch: async (page) => {
    const detail = await fetchPosts(page)
    if (page === headPage) {
      const current = pageNo(detail.page, page)
      firstPage.value = current
      // 倒序时列表从新到旧：上面是更晚的页，下面是更早的页
      hasAbove.value = reverse.value ? current < detail.page.totalPage : detail.page.hasPrev
    }
    adopt(detail)
    return detail
  },
  // 服务端的 desc 只是把每一页倒过来排，页码仍是正序的页码：倒序往下翻是更早的页
  next: (page, cursor) => {
    const current = pageNo(page.page, cursor)
    if (reverse.value) return current > 1 ? current - 1 : null
    return page.page.hasMore ? current + 1 : null
  },
  items: (detail) => detail.posts,
  key: (post) => post.id
})

provide(galleryKey, () => collectImages(posts.value))
/** 页头的吧标识要吧头像，而帖子接口不带它：本地缓存里也没有（从链接 / 搜索直接进帖）时查一次吧信息。 */
const avatarAsked = new Set<number>()
function ensureForumAvatar(): void {
  const current = forum.value
  if (!current || avatarAsked.has(current.id) || forumOf(current.id)?.avatar) return
  avatarAsked.add(current.id)
  call(commands.getForumDetail(null, current.id))
    .then((detail) => rememberForum({ id: detail.fid, name: detail.fname, avatar: detail.avatar }))
    .catch(() => undefined)
}

const forumBadge = computed<ForumRef | null>(() =>
  forum.value ? { id: forum.value.id, name: forum.value.name, avatar: forumOf(forum.value.id)?.avatar ?? '' } : null
)

/** 首楼（楼主正文）排在已加载列表最前面时并入页头，与后面的回复分开。
 *  从中间的页或倒序进来时首楼不在最前，照常留在楼层列表里，不挪动位置。 */
const opPost = computed(() => {
  const first = posts.value[0]
  if (!first || !meta.value) return null
  // 首楼的 pid 就是主题帖的 firstPostId；楼层号兜底
  return first.id === meta.value.firstPostId || first.floor === 1 ? first : null
})
const replies = computed(() => (opPost.value ? posts.value.slice(1) : posts.value))
/** 首楼并入页头后它的属地跟到页头的时间行（与楼层里的写法一致）。 */
const opIp = computed(() => (settings.showUserId && opPost.value ? opPost.value.author.ipAddress : ''))
const headerSub = computed(() => {
  if (!meta.value) return ''
  const parts = [formatTime(meta.value.createTime)]
  if (opIp.value) parts.push(`IP ${opIp.value}`)
  return parts.join(' · ')
})

/**
 * 进页面 / 刷新。倒序默认从末页看起（最新的回复在前），而服务端的 desc 要自己问出总页数，
 * 所以先拉一次第 1 页；站内链接带了页码 / 楼层时直接落在那一页；
 * 带了某一层（通知、搜索命中、回复列表）时先问出它在第几页。
 */
async function reset(position = false, fromFirst = false): Promise<void> {
  const version = ++resetVersion
  pendingArrival = null
  locationError.value = ''
  let page = fromFirst
    ? 1
    : (props.route.page ?? (props.route.floor ? Math.max(1, Math.ceil(props.route.floor / PAGE_SIZE)) : 1))
  let hit: Arrival | null = null
  if (position && (props.route.commentId || props.route.postId)) {
    try {
      hit = await resolveArrival()
      if (version !== resetVersion) return
      if (hit) page = await locate(hit.postId)
    } catch (err) {
      if (version !== resetVersion) return
      hit = null
      locationError.value =
        err instanceof ApiError && err.code === 29
          ? t('这条回复所在的楼层已不存在', 'The parent post for this reply no longer exists.')
          : t('无法定位回复：', 'Could not locate reply: ') + errorMessage(err)
    }
  } else if (!fromFirst && reverse.value && props.route.page === undefined && !props.route.floor) {
    try {
      page = (await fetchPosts(1)).page.totalPage
    } catch {
      // 失败就按第 1 页走，错误由下面的加载显示出来
    }
  }
  if (version !== resetVersion) return
  headPage = page
  await reloadList()
  await nextTick()
  if (version !== resetVersion || error.value) return
  pendingArrival = hit
  if (scroller) jumpToTarget()
}

/** 顶部的「查看前面 / 后面的楼层」：把相邻的一页补到列表前面，滚动位置跟着内容走。 */
async function loadAbove(): Promise<void> {
  if (loadingAbove.value || !hasAbove.value) return
  loadingAbove.value = true
  const before = scroller?.scrollHeight ?? 0
  try {
    const requested = firstPage.value + (reverse.value ? 1 : -1)
    const detail = await fetchPosts(requested)
    const seen = new Set(posts.value.map((post) => post.id))
    posts.value = [...detail.posts.filter((post) => !seen.has(post.id)), ...posts.value]
    const current = pageNo(detail.page, requested)
    firstPage.value = current
    hasAbove.value = reverse.value ? current < detail.page.totalPage : detail.page.hasPrev
    await nextTick()
    if (scroller) scroller.scrollTop += scroller.scrollHeight - before
  } catch (err) {
    toast(errorMessage(err), { icon: 'info' })
  } finally {
    loadingAbove.value = false
  }
}

function fromStart() {
  toTop()
  void reset(false, true)
}
const state = computed(() => {
  if (loading.value || !loaded.value) return 'loading'
  if (error.value) return 'error'
  return hasMore.value ? 'more' : 'end'
})
/** 列表上方还有没加载的楼层时，顶部给一个入口（正序是更早的楼层，倒序是更晚的）。 */
const showAbove = computed(() => hasAbove.value)
/** 楼层列表区（含「加载更多」）是否渲染：首楼并入页头后，只剩它且还有下一页时也要能接着翻。 */
const listShown = computed(() => replies.value.length > 0 || (!!opPost.value && state.value !== 'end'))

/* ---------- 进页面后定位：站内链接带的楼层 pid / 楼层数 ---------- */
function jumpToTarget(): void {
  if (!root.value) return
  const hit = pendingArrival
  pendingArrival = null
  if (hit && root.value.querySelector(`#floor-${hit.postId}`)) {
    jumpTo(String(hit.postId))
    // 从回复列表的楼中楼条目进来：顺带打开这一层的楼中楼面板，高亮那一条
    // （不套叙事线过滤：要找的那条回复不一定在对话链里）
    if (hit.commentId !== undefined) {
      if (ui.modal) {
        locationError.value = t(
          '已定位到所在楼层，可重新定位以查看目标回复',
          'Found the parent post. Try locating the reply again to view it.'
        )
        return
      }
      const post = posts.value.find((item) => item.id === hit.postId)
      if (post)
        openSubs(post, { comment: null, narrative: false, focus: false, highlightId: hit.commentId }, hit.context)
    }
    return
  }
  if (hit) locationError.value = t('当前页面未找到目标楼层', 'Could not find the requested post on this page.')
  const floor = props.route.floor
  if (floor) {
    // 楼层号不连续（有被删的楼）：落到不小于目标的第一层
    const el = [...root.value.querySelectorAll<HTMLElement>('.floor')].find((x) => Number(x.dataset.floor) >= floor)
    if (el) jumpTo(el.id.slice(6))
  }
}

/* ---------- floor geometry + scroll spy (root = pane scroller) ---------- */
/* `geo` feeds the edge navigator: every floor's offset from the top of the
   content, plus the content height and the visible height of the pane. */
const geo = reactive({ tops: {} as Record<string, number>, contentH: 0, viewH: 0 })
let scroller: HTMLElement | null = null
let spyTimer = 0
let progressTimer = 0

function savePosition() {
  if (!progressTimer) return
  clearTimeout(progressTimer)
  progressTimer = 0
  saveReadingProgress(tid.value, Number(currentKey.value), currentFloor.value, visitOwner)
}
function scheduleProgress() {
  if (!visitOwner || visitOwner !== recordingOwner.value) return
  clearTimeout(progressTimer)
  progressTimer = window.setTimeout(savePosition, 320)
}
let scrollRevealTimer = 0
let lastScrollTop = 0
let sizeObserver: ResizeObserver | null = null
const currentFloor = ref(0)
const currentKey = ref('') // key of the floor in view (the post's pid)
const scrolling = ref(false)
const nearBottom = ref(false)
const composerEngaged = ref(false)
const composerHover = ref(false)
const composerHidden = computed(
  () => scrolling.value && !composerEngaged.value && !composerHover.value && !nearBottom.value
)

function measure(): void {
  if (!root.value || !scroller) return
  // viewport y of the content origin → offsets stay valid while scrolling
  const origin = scroller.getBoundingClientRect().top - scroller.scrollTop
  const tops: Record<string, number> = {}
  for (const el of root.value.querySelectorAll<HTMLElement>('.floor')) {
    tops[el.id.slice(6)] = el.getBoundingClientRect().top - origin
  }
  geo.tops = tops
  geo.contentH = scroller.scrollHeight
  geo.viewH = scroller.clientHeight
}

function runSpy(): void {
  if (!root.value || !scroller) return
  const base = scroller.getBoundingClientRect().top + 110
  const els = root.value.querySelectorAll<HTMLElement>('.floor')
  let cur: HTMLElement | undefined
  for (const el of els) {
    if (el.getBoundingClientRect().top <= base) cur = el
    else break
  }
  // above the first floor (thread header in view) the first floor counts as current
  cur ||= els[0]
  if (scroller.scrollTop > 0 && scroller.scrollHeight - scroller.clientHeight - scroller.scrollTop < 3)
    cur = els[els.length - 1]
  if (cur) {
    currentKey.value = cur.id.slice(6)
    if (cur.dataset.floor) currentFloor.value = Number(cur.dataset.floor)
  }
}

function updateScrollBottom(): void {
  if (!scroller) return
  nearBottom.value = scroller.scrollHeight - scroller.scrollTop - scroller.clientHeight < 64
}

/* timer-throttled on purpose: animation frames stop when the window is hidden */
function onScroll(): void {
  if (scroller) {
    const top = scroller.scrollTop
    const delta = Math.abs(top - lastScrollTop)
    lastScrollTop = top
    updateScrollBottom()
    if (delta >= 3 && !nearBottom.value) {
      scrolling.value = true
      clearTimeout(scrollRevealTimer)
      scrollRevealTimer = window.setTimeout(() => {
        scrolling.value = false
      }, 420)
    } else if (nearBottom.value) {
      clearTimeout(scrollRevealTimer)
      scrolling.value = false
    }
  }
  scheduleProgress()
  if (spyTimer) return
  spyTimer = window.setTimeout(() => {
    spyTimer = 0
    runSpy()
  }, 16)
}

// 在本窗格已渲染的正文中查找，标记由 Vue 输出，避免篡改正文 DOM 或触发额外翻页。
const finding = ref(false)
const findInput = ref<HTMLInputElement | null>(null)
const findText = ref('')
const searchWord = computed(() => (finding.value ? findText.value.trim() : ''))
const hits = shallowRef<HTMLElement[]>([])
const selected = ref(-1)
function showFind() {
  finding.value = true
  void nextTick(() => {
    findInput.value?.focus({ preventScroll: true })
    findInput.value?.select()
  })
}
function closeFind() {
  finding.value = false
  findText.value = ''
}
function selectHit(index: number) {
  const list = hits.value
  if (!list.length) return
  list[selected.value]?.classList.remove('current')
  selected.value = (index + list.length) % list.length
  const el = list[selected.value]
  el?.classList.add('current')
  el?.scrollIntoView({ block: 'center', behavior: 'instant' })
}
function findKeys(e: KeyboardEvent) {
  if (e.defaultPrevented || isImeKey(e) || ui.modal || ui.ctx || ui.popover || props.pane !== ws.focused) return
  if ((e.ctrlKey || e.metaKey) && !e.altKey && e.key.toLowerCase() === 'f' && meta.value) {
    e.preventDefault()
    showFind()
  } else if (finding.value && e.key === 'Escape') {
    e.preventDefault()
    closeFind()
  } else if (finding.value && (e.key === 'F3' || (e.target === findInput.value && e.key === 'Enter'))) {
    e.preventDefault()
    selectHit(selected.value + (e.shiftKey ? -1 : 1))
  }
}
watch(
  [searchWord, posts],
  ([q], [prev]) => {
    const old = hits.value[selected.value]
    old?.classList.remove('current')
    hits.value =
      q && root.value ? Array.from(root.value.querySelectorAll<HTMLElement>('.fl-text mark,.th-title mark')) : []
    selected.value = old && q === prev ? hits.value.indexOf(old) : -1
    if (selected.value >= 0) old?.classList.add('current')
    else if (hits.value.length && scroller) selectHit(0)
  },
  { flush: 'post' }
)

// 每个窗格共用一个滚动容器。KeepAlive 初次挂载也会激活，避免重复绑定。
function startTracking(): void {
  if (scroller) return
  scroller = root.value?.closest<HTMLElement>('.pane-scroll') ?? null
  if (!scroller) return
  lastScrollTop = scroller.scrollTop
  updateScrollBottom()
  window.addEventListener('keydown', findKeys, true)
  window.addEventListener('pagehide', savePosition)
  scroller.addEventListener('scroll', onScroll, { passive: true })
  // images / fonts / resizing change the layout → re-measure
  sizeObserver = new ResizeObserver(measure)
  if (root.value) sizeObserver.observe(root.value)
  sizeObserver.observe(scroller)
  measure()
  runSpy()
  if (pendingArrival) jumpToTarget()
}
function stopTracking(): void {
  savePosition()
  window.removeEventListener('keydown', findKeys, true)
  window.removeEventListener('pagehide', savePosition)
  scroller?.removeEventListener('scroll', onScroll)
  scroller = null
  sizeObserver?.disconnect()
  sizeObserver = null
  clearTimeout(spyTimer)
  clearTimeout(scrollRevealTimer)
  spyTimer = 0
  scrollRevealTimer = 0
  scrolling.value = false
}
onMounted(() => {
  startTracking()
  void reset(true)
})
onActivated(startTracking)
onDeactivated(stopTracking)
onBeforeUnmount(() => {
  resetVersion++
  stopTracking()
})

/* reordering or appending the floors changes the layout */
watch(posts, () =>
  nextTick(() => {
    measure()
    runSpy()
  })
)
watch(
  () => props.route,
  (route) => {
    if (route.commentId || route.postId) void reset(true)
  }
)
watch(
  () => props.reload,
  () => void reset()
)
// 只看楼主 / 倒序是服务端的筛选和排序：从头重新拉
watch([opOnly, reverse], () => {
  toTop()
  void reset()
})

function jumpTo(key: string): void {
  if (!root.value) return
  const el = [...root.value.querySelectorAll<HTMLElement>('.floor')].find((x) => x.id === `floor-${key}`)
  if (!el) return
  el.scrollIntoView({ behavior: 'smooth', block: 'start' })
  el.classList.remove('is-target')
  void el.offsetWidth
  el.classList.add('is-target')
  currentKey.value = key
  if (el.dataset.floor) currentFloor.value = Number(el.dataset.floor)
}
function jumpToFloor(n: number): void {
  const el = root.value && root.value.querySelector<HTMLElement>(`[data-floor="${n}"]`)
  if (el) jumpTo(el.id.slice(6))
}
function toTop(): void {
  scroller && scroller.scrollTo({ top: 0, behavior: 'smooth' })
}
watch(
  () => props.route.floor,
  (fl) => fl && nextTick(() => jumpToFloor(fl))
)

/* ---------- 楼层导航条 ---------- */
const navItems = computed<FloorNavItem[]>(() =>
  posts.value.map((post) => ({
    key: String(post.id),
    floor: post.floor,
    mine: session.user?.uid === post.authorId,
    author: post.author.nickName || post.author.userName,
    avatar: avatarUrl(post.author.portrait),
    isOp: post.isThreadAuthor,
    text: post.text
  }))
)
const navForum = computed<FloorNavForum | null>(() =>
  forum.value
    ? { name: forum.value.name, avatar: forumOf(forum.value.id)?.avatar ?? '', level: levelOf(forum.value.id) ?? null }
    : null
)

/* ---------- 互动 ---------- */
function patchPost(id: number, patch: Partial<Post>): void {
  posts.value = posts.value.map((post) => (post.id === id ? { ...post, ...patch } : post))
}

function likeTarget(post: Post): AgreeTarget {
  const thread = meta.value
  // 给首楼点赞 = 给整个主题帖点赞（obj_type 3，post_id 用首楼 pid）
  if (thread && post.id === thread.firstPostId) {
    return { thread: { threadId: thread.id, firstFloorPid: thread.firstPostId } }
  }
  return { floor: { threadId: thread?.id ?? tid.value, postId: post.id } }
}

async function toggleLike(post: Post): Promise<void> {
  if (!session.user) {
    openModal('login')
    return
  }
  if (liking.has(post.id)) return
  liking.add(post.id)
  const on = !post.hasAgree
  // 乐观更新：失败再回滚
  patchPost(post.id, { hasAgree: on, agree: post.agree + (on ? 1 : -1) })
  try {
    const result = await call(commands.agree(likeTarget(post), on ? 'like' : 'undo'))
    patchPost(post.id, { agree: result.score })
  } catch (err) {
    patchPost(post.id, { hasAgree: post.hasAgree, agree: post.agree })
    toast(errorMessage(err), { icon: 'info' })
  } finally {
    liking.delete(post.id)
  }
}

/** 举报某一层：向服务端取举报页地址并在系统浏览器打开。 */
async function reportPost(post: Post): Promise<void> {
  if (!needAccount()) return
  try {
    const info = await call(commands.getReportUrl(post.id))
    openExternal(info.url)
  } catch (err) {
    toast(errorMessage(err), { icon: 'info' })
  }
}

/** 收藏 / 取消收藏都要登录态：游客点过去直接弹登录框。 */
function needAccount(): boolean {
  if (session.user) return true
  openModal('login')
  return false
}

async function toggleFavorite(): Promise<void> {
  if (!needAccount() || !meta.value || !forum.value) return
  const on = !favorited.value
  favorited.value = on
  try {
    if (on) await call(commands.storeThread(meta.value.id, meta.value.firstPostId))
    else await call(commands.unstoreThread(meta.value.id, forum.value.id))
    toast(on ? t('已收藏', 'Saved to favorites') : t('已取消收藏', 'Removed from favorites'), {
      icon: on ? 'favoriteFilled' : 'info'
    })
  } catch (err) {
    favorited.value = !on
    toast(errorMessage(err), { icon: 'info' })
  }
}

const copyingContent = ref(false)
async function copyContent() {
  const thread = meta.value
  if (!thread || copyingContent.value) return
  copyingContent.value = true
  try {
    // 定位到深页时也只取主帖，不能把当前页第一条回复误作主帖。
    const isMain = (post: Post) => post.id === thread.firstPostId || post.floor === 1
    let main = posts.value.find(isMain)
    if (!main) {
      const first = await call(commands.getPosts(thread.id, 1, 2, 'asc', false, false, null))
      main = first.posts.find(isMain)
    }
    // Post.text 末尾可能有独立签名，只复制正文。
    const text =
      main?.sign && main.text.endsWith('\n' + main.sign)
        ? main.text.slice(0, -main.sign.length - 1).trim()
        : main?.text.trim()
    if (!text) {
      toast(t('主帖没有可复制的文字', 'The original post has no text to copy.'), { icon: 'info' })
      return
    }
    const ok = await copyText(text)
    toast(ok ? t('已复制主帖内容', 'Original post copied') : t('复制失败', 'Could not copy'), {
      icon: ok ? 'copy' : 'info'
    })
  } catch (err) {
    toast(errorMessage(err), { icon: 'info' })
  } finally {
    copyingContent.value = false
  }
}

function replyMenu(event: MouseEvent, post: Post) {
  if (!meta.value || post.id === meta.value.firstPostId || post.floor <= 1) return
  const target = event.target
  // 图片仍走看图菜单。楼中楼预览不继承父楼层的 Markdown 操作。
  if (
    !(target instanceof Element) ||
    target.closest('img[data-full-src], .mgrid-item, .fl-subposts, video, input, textarea')
  )
    return
  openCtx('threadPage', event, {
    pane: props.pane,
    threadId: tid.value,
    selected: window.getSelection()?.toString().trim(),
    blockText: post.text,
    markdown: replyMarkdown(tid.value, meta.value.title, post)
  })
}

async function share(): Promise<void> {
  toast((await copyText(threadUrl(tid.value))) ? t('链接已复制', 'Link copied') : t('复制失败', 'Could not copy'), {
    icon: 'copy'
  })
}

function openSubs(post: Post, options: SubReplyOptions, context?: CommentPage): void {
  openModal('subReply', {
    threadId: tid.value,
    postId: post.id,
    floor: post.floor,
    excerpt: post.text,
    narrative: options.narrative,
    focus: options.focus,
    highlightId: options.highlightId ?? options.comment?.id ?? null,
    context,
    onPosted: () => patchPost(post.id, { replyNum: post.replyNum + 1 })
  })
}

/** 回复主题成功：把末页新出现的楼层补进来，并滚到刚发的那一层。 */
async function onSent(postId: number): Promise<void> {
  // 新回复落在末页；刚发出的这一条可能把末页顶出新的一页，所以总页数以最新返回的为准
  const stale = totalPage.value
  const latest = await fetchPosts(stale).then(
    (detail) => detail.page.totalPage,
    () => stale
  )
  const last = Math.max(stale, latest)
  if (opOnly.value || reverse.value || hasMore.value) {
    // 当前是筛选 / 倒序视图，或者还没翻到末页：把视图换成末页
    headPage = last
    await reloadList()
  } else {
    try {
      const detail = await fetchPosts(last)
      const seen = new Set(posts.value.map((post) => post.id))
      posts.value = [...posts.value, ...detail.posts.filter((post) => !seen.has(post.id))]
    } catch {
      // 新楼层没补进来不影响「已发出」
    }
  }
  await nextTick()
  jumpTo(String(postId))
}
</script>

<template>
  <div
    ref="root"
    class="page thread reading-paper"
    :data-reading-post="currentKey"
    :style="{ '--frgb': 'var(--accent-rgb)' }"
  >
    <div v-if="canReturnToList" class="th-back-slot">
      <IconButton icon="back" :title="t('返回列表 (Alt+←)', 'Back to list (Alt+←)')" :size="20" @click="back(pane)" />
    </div>
    <template v-if="meta && forum">
      <div v-if="finding" class="find-wrap">
        <div class="find-bar" role="search">
          <Icon name="search" :size="16" />
          <input
            ref="findInput"
            v-model="findText"
            :aria-label="t('帖内搜索', 'Find in thread')"
            :placeholder="t('查找已加载楼层', 'Find in loaded posts')"
            maxlength="100"
            spellcheck="false"
          />
          <span v-if="searchWord" class="num" aria-live="polite">{{
            hits.length ? selected + 1 + ' / ' + hits.length : t('无匹配', 'No matches')
          }}</span>
          <button
            class="icon-btn icon-btn-sm"
            type="button"
            :title="t('上一个 (Shift + Enter)', 'Previous (Shift + Enter)')"
            :disabled="!hits.length"
            @click="selectHit(selected - 1)"
          >
            <Icon name="chevronUp" :size="16" />
          </button>
          <button
            class="icon-btn icon-btn-sm"
            type="button"
            :title="t('下一个 (Enter)', 'Next (Enter)')"
            :disabled="!hits.length"
            @click="selectHit(selected + 1)"
          >
            <Icon name="chevronDown" :size="16" />
          </button>
          <button
            class="icon-btn icon-btn-sm"
            type="button"
            :title="t('关闭帖内搜索 (Esc)', 'Close find bar (Esc)')"
            @click="closeFind"
          >
            <Icon name="close" :size="16" />
          </button>
        </div>
      </div>
      <FloorNav
        v-model:op-only="opOnly"
        v-model:reverse="reverse"
        v-model:no-img="noImg"
        :items="navItems"
        :geo="geo"
        :current="currentKey"
        :forum="navForum"
        :total="meta.replyNum"
        :page-size="PAGE_SIZE"
        @jump="(it) => jumpTo(it.key)"
        @top="toTop"
      />
      <div class="page-duo">
        <div class="page-col">
          <div v-if="locationError" class="th-prev">
            <span>{{ locationError }}</span>
            <button class="btn btn-ghost btn-sm" type="button" @click="reset(true)">
              {{ t('重新定位', 'Locate again') }}
            </button>
            <button class="btn btn-ghost btn-sm" type="button" @click="fromStart">
              {{ t('从头看', 'Read from start') }}
            </button>
          </div>
          <ForumBadge
            v-if="forumBadge"
            class="th-forum"
            :forum="forumBadge"
            size="md"
            arrow
            @click="navigate({ view: 'bar', forumId: forum.id })"
          />
          <h1 class="th-title selectable">
            <span v-if="meta.isTop" class="badge badge-hot">{{ t('顶', 'Pinned') }}</span>
            <span v-if="meta.isGood" class="badge badge-good">{{ t('精', 'Featured') }}</span><FindText
              :text="meta.title"
              :query="searchWord"
            />
          </h1>
          <div class="th-meta">
            <Avatar :src="avatarUrl(meta.author.portrait)" :name="authorName" :size="40" :radius="20" />
            <div class="grow">
              <div class="th-author">
                {{ authorName }} <LevelBadge :level="meta.author.level" :show-title="false" />
              </div>
              <div class="th-sub">
                {{ headerSub }} · <span class="num">{{ formatCount(meta.viewNum) }}</span>
                {{ t('浏览', meta.viewNum === 1 ? 'view' : 'views') }} ·
                <span class="num">{{ formatCount(meta.replyNum) }}</span>
                {{ t('回复', meta.replyNum === 1 ? 'reply' : 'replies') }}
              </div>
            </div>
            <button
              class="icon-btn"
              :class="{ 'is-active': favorited }"
              type="button"
              :title="favorited ? t('取消收藏', 'Remove from favorites') : t('收藏', 'Add to favorites')"
              @click="toggleFavorite"
            >
              <Icon :name="favorited ? 'favoriteFilled' : 'favorite'" :size="18" />
            </button>
            <button
              class="icon-btn"
              type="button"
              :title="t('复制内容', 'Copy post text')"
              :disabled="copyingContent"
              @click="copyContent"
            >
              <Icon name="copy" :size="18" />
            </button>
            <button class="icon-btn" type="button" :title="t('复制帖子链接', 'Copy thread link')" @click="share">
              <Icon name="link" :size="18" />
            </button>
            <button
              class="icon-btn"
              type="button"
              :title="t('更多', 'More')"
              @click="openCtx('thread', $event, { id: tid })"
            >
              <Icon name="more" :size="18" />
            </button>
          </div>

          <!-- 主楼：楼主正文并入页头，排在工具栏上面，与后面的回复分开 -->
          <FloorItem
            v-if="opPost"
            :post="opPost"
            :mine="session.user?.uid === opPost.authorId"
            :highlight="searchWord"
            :no-img="noImg"
            :narrative="narrative"
            :expanded="!!expanded[opPost.id]"
            op-block
            @like="toggleLike(opPost)"
            @expand="expanded[opPost.id] = true"
            @open-subs="openSubs(opPost, $event)"
            @report="reportPost(opPost)"
          />

          <div class="sticky-bar th-tools" :class="{ 'has-op': !!opPost }">
            <button class="chip th-chip" :class="{ 'is-on': opOnly }" type="button" @click="opOnly = !opOnly">
              <Icon name="user" :size="14" />{{ t('只看楼主', 'OP only') }}
            </button>
            <button class="chip th-chip" :class="{ 'is-on': reverse }" type="button" @click="reverse = !reverse">
              <Icon :name="reverse ? 'sortUp' : 'sortDown'" :size="14" />{{
                reverse ? t('倒序', 'Newest first') : t('正序', 'Oldest first')
              }}
            </button>
            <button class="chip th-chip" :class="{ 'is-on': noImg }" type="button" @click="noImg = !noImg">
              <Icon name="imageOff" :size="14" />{{ t('无图', 'Hide images') }}
            </button>
            <button
              class="chip th-chip"
              :class="{ 'is-on': narrative }"
              type="button"
              :title="t('高亮楼中楼里的对话叙事线', 'Highlight conversations in nested replies')"
              @click="narrative = !narrative"
            >
              <Icon name="spark" :size="14" />{{ t('叙事线', 'Conversation') }}
            </button>
            <button
              class="chip th-chip"
              :class="{ 'is-on': finding }"
              type="button"
              :title="t('帖内搜索 (Ctrl + F)', 'Find in thread (Ctrl + F)')"
              @click="showFind"
            >
              <Icon name="search" :size="15" /><span>{{ t('帖内搜索', 'Find in thread') }}</span>
            </button>
            <span class="spacer" />
            <span class="th-progress num">#{{ currentFloor || 1 }}{{ t(' 楼', '') }}</span>
          </div>

          <div v-if="showAbove" class="th-prev">
            <button class="btn btn-ghost btn-sm" type="button" :disabled="loadingAbove" @click="loadAbove">
              <span v-if="loadingAbove" class="spinner"></span>
              <Icon v-else :name="reverse ? 'sortDown' : 'sortUp'" :size="14" />{{
                loadingAbove
                  ? t('加载中…', 'Loading…')
                  : reverse
                    ? t('查看后面的楼层', 'Show newer posts')
                    : t('查看前面的楼层', 'Show older posts')
              }}
            </button>
          </div>

          <div v-if="opPost && replies.length" class="th-replies">
            {{ t('回复', 'Replies') }}<span class="num">{{ formatCount(meta.replyNum) }}</span>
          </div>

          <FloorItem
            v-for="post in replies"
            :key="post.id"
            :post="post"
            :mine="session.user?.uid === post.authorId"
            :highlight="searchWord"
            :no-img="noImg"
            :narrative="narrative"
            :expanded="!!expanded[post.id]"
            @contextmenu="replyMenu($event, post)"
            @like="toggleLike(post)"
            @expand="expanded[post.id] = true"
            @open-subs="openSubs(post, $event)"
            @report="reportPost(post)"
          />

          <div v-if="paused" class="th-prev">
            <span>{{ t('本页没有新楼层', 'No new posts on this page') }}</span><button
              class="btn btn-sm"
              type="button"
              @click="retryEmpty"
            >
              {{ t('重试本页', 'Retry this page') }}</button
            ><button class="btn btn-sm" type="button" @click="loadMore">
              {{ t('继续加载下一页', 'Load next page') }}
            </button>
          </div>
          <LoadMore v-else-if="listShown" :state="state" @more="loadMore" @retry="loadMore">
            <template #error>{{ error }}</template>
          </LoadMore>
          <div v-else-if="state === 'loading'" class="empty th-state">
            <span class="spinner"></span>{{ t('加载中…', 'Loading…') }}
          </div>
          <div v-else-if="state === 'error'" class="empty th-state">
            <Icon name="info" :size="28" />
            <b>{{ t('加载失败', 'Could not load') }}</b>
            <span>{{ error }}</span>
            <button class="btn" type="button" @click="loadMore">{{ t('重试', 'Retry') }}</button>
          </div>
          <div v-else-if="loaded" class="empty th-state">
            <span>{{
              opPost ? t('还没有回复，来抢沙发', 'Be the first to reply.') : t('这个帖子还没有回复', 'No replies yet')
            }}</span>
          </div>

          <div
            v-if="settings.labPosting && posts.length"
            class="th-composer-dock"
            :class="{ 'is-hidden': composerHidden }"
            @pointerenter="composerHover = true"
            @pointerleave="composerHover = false"
          >
            <ReplyComposer
              :key="session.user?.uid"
              :thread-id="tid"
              :forum-id="forum.id"
              :forum-name="forum.name"
              floating
              @sent="onSent"
              @engaged-change="composerEngaged = $event"
            />
          </div>
          <div v-else-if="!settings.labPosting" class="th-closed">
            <Icon name="beaker" :size="16" />
            <span>{{
              t('发帖与回帖属于实验室功能，默认关闭', 'Posting and replies are experimental and disabled by default.')
            }}</span>
            <button class="th-lab-btn" type="button" @click="navigate({ view: 'settings', section: 'lab' })">
              {{ t('前往实验室开启', 'Enable in Labs') }}
            </button>
          </div>
        </div>
      </div>
    </template>

    <div v-else class="empty th-state">
      <span v-if="state === 'loading'" class="spinner"></span>
      <Icon v-else name="info" :size="28" />
      <b v-if="state !== 'loading'">{{ t('加载失败', 'Could not load') }}</b>
      <span v-if="error">{{ error }}</span>
      <button v-if="state === 'error'" class="btn" type="button" @click="reset(true)">{{ t('重试', 'Retry') }}</button>
      <span v-else-if="state === 'loading'">{{ t('加载中…', 'Loading…') }}</span>
    </div>
  </div>
</template>

<style scoped>
/* the top spacing lives on the content column, not on the root, so the sticky
   floor navigator sits exactly at the top edge of the pane at any scroll position */
.thread .page-duo {
  padding-top: 42px;
}
/* 吧标识本体（框、头像、吧名）的样式在 components/ui/ForumBadge.vue 里 */
.th-forum {
  margin-left: -6px;
}
.thread {
  min-height: 100%;
}
/* 按当前窗格内阅读列左侧的实际留白决定是否显示。 */
.th-back-slot {
  position: sticky;
  top: 50%;
  height: 0;
  width: max(0px, (100% - var(--reading-width)) / 2);
  container: thread-gutter / inline-size;
  z-index: 2;
}
.th-back-slot .icon-btn {
  display: none;
  position: absolute;
  right: var(--space-lg);
  translate: 0 -50%;
  border-radius: var(--radius-pill);
  border: 1px solid var(--stroke);
  background: var(--bg-surface);
  color: var(--text-3);
}
.th-back-slot .icon-btn:hover {
  background: var(--accent-soft);
  color: var(--accent);
}
@container thread-gutter (min-width: 48px) {
  .th-back-slot .icon-btn {
    display: grid;
  }
}
.th-title {
  margin-top: 10px;
  font-family: var(--font-display);
  font-size: var(--fs-2xl);
  font-weight: 700;
  line-height: 1.35;
  letter-spacing: -0.01em;
}
.th-title .badge {
  margin-right: 8px;
  vertical-align: 5px;
}
.th-meta {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-top: 14px;
}
.grow {
  flex: 1;
  min-width: 0;
}
.th-author {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: var(--fs-sm);
  font-weight: 600;
}
.th-sub {
  margin-top: 1px;
  font-size: var(--fs-xs);
  color: var(--text-3);
}
@container pane (max-width: 460px) {
  .th-meta {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) repeat(4, auto);
    gap: 6px;
  }
  .th-meta .grow {
    display: contents;
  }
  .th-author {
    overflow-wrap: anywhere;
  }
  .th-sub {
    grid-area: 2 / 1 / auto / -1;
  }
}
.th-tools {
  margin-top: 14px;
  gap: 6px;
}
.th-chip {
  height: 28px;
  background: transparent;
  box-shadow: inset 0 0 0 1px var(--stroke-strong);
  font-size: var(--fs-xs);
}
.th-chip:hover {
  background: var(--bg-subtle);
  color: var(--text-1);
}
.th-chip.is-on {
  background: var(--accent-soft);
  color: var(--accent);
  box-shadow: inset 0 0 0 1px var(--accent-border);
}
.th-progress {
  font-size: var(--fs-xs);
  color: var(--text-3);
  white-space: nowrap;
  flex-shrink: 0;
}
.th-tools {
  flex-wrap: wrap;
}
/* 主楼在上：工具栏上面也画一条发丝线，把楼主正文和回复隔开 */
.th-tools.has-op {
  margin-top: 8px;
}
.th-tools.has-op::before {
  content: '';
  position: absolute;
  left: 0;
  right: 0;
  top: 0;
  height: 1px;
  background: var(--stroke);
}
.th-replies {
  display: flex;
  align-items: baseline;
  gap: 8px;
  padding-top: 16px;
  font-size: var(--fs-sm);
  font-weight: 600;
  color: var(--text-2);
}
.th-replies .num {
  font-size: var(--fs-xs);
  font-weight: 400;
  color: var(--text-3);
}
.th-prev {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--space-sm);
  justify-content: center;
  padding: 14px 0 4px;
}
.th-prev .spinner {
  width: 14px;
  height: 14px;
}
.th-state {
  min-height: 320px;
  gap: 10px;
  font-size: var(--fs-sm);
}
.th-state b {
  font-size: var(--fs-md);
  color: var(--text-1);
}
.th-state span:not(.spinner) {
  color: var(--text-3);
}
.th-closed {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  flex-wrap: wrap;
  padding: 14px;
  border-radius: var(--radius-md);
  background: var(--bg-sunken);
  color: var(--text-3);
  font-size: var(--fs-sm);
}
.th-lab-btn {
  color: var(--accent);
  font-weight: 600;
}
.th-composer-dock {
  position: sticky;
  bottom: 14px;
  z-index: 25;
  margin-top: 20px;
  transition:
    transform 240ms var(--ease-out),
    opacity 190ms var(--ease-out);
}
.th-composer-dock.is-hidden {
  opacity: 0;
  transform: translateY(calc(100% + 28px));
  pointer-events: none;
}
.th-lab-btn:hover {
  text-decoration: underline;
}
.find-wrap {
  position: sticky;
  top: var(--space-sm);
  height: 0;
  z-index: 7;
  pointer-events: none;
}
.find-bar {
  pointer-events: auto;
  display: flex;
  align-items: center;
  gap: var(--space-xs);
  max-width: 100%;
  width: 370px;
  margin-left: auto;
  padding: var(--space-xs) var(--space-sm);
  border-radius: var(--radius-md);
  background: var(--bg-surface);
  color: var(--text-2);
  box-shadow: var(--shadow-pop);
  font-size: var(--fs-xs);
}
.find-bar input {
  min-width: 0;
  flex: 1;
  height: 30px;
  outline: 0;
  background: transparent;
  border: 0;
  color: var(--text-1);
  font-size: var(--fs-sm);
}
.find-bar:focus-within {
  box-shadow:
    var(--shadow-pop),
    inset 0 -2px var(--accent);
}
.th-title,
.th-author {
  overflow-wrap: anywhere;
}
@container pane (max-width:590px) {
  .th-chip {
    padding-inline: var(--space-sm);
    gap: var(--space-xs);
  }
  .th-chip span,
  .th-progress,
  .th-tools .spacer {
    display: none;
  }
}
@container pane (max-width:420px) {
  .th-chip:not(:last-of-type) :deep(.icon) {
    display: none;
  }
  .th-tools {
    gap: var(--space-xs);
  }
  .th-chip {
    padding-inline: var(--space-xs);
    flex: 1;
    justify-content: center;
  }
  .th-chip:last-of-type {
    flex: none;
    width: 28px;
  }
  .th-meta {
    gap: var(--space-xs);
  }
  .th-meta .icon-btn {
    width: 26px;
  }
  .th-author {
    flex-wrap: wrap;
  }
}
</style>
