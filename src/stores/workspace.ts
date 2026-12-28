/* ==========================================================================
   Workspace store — unified Edge-style tab strip, two panes, per-tab history.

   Navigation model (browser-like):
   · one `tabs` array; each tab belongs to a pane ('left' | 'right') and owns a
     history stack. Clicking things navigates the active tab in place, so the
     titlebar Back / Forward always work and restore scroll position.
   · opening a thread follows the user's preference unless a modifier overrides it.
   · the split is a property of the window: turning it on reveals a second pane;
     "side open" (hover ⫿ / Shift+click / middle-click) targets the other pane.
   · when the split is on and the other pane is showing a thread, clicking a
     thread in this pane updates that thread (list ⇄ reader master/detail).

   吧名 / 帖子标题来自 library 缓存（路由里只有 id），打开列表卡片时先登记再导航。
   ========================================================================== */
import { t } from '../lib/i18n.ts'
import { computed, reactive, watch } from 'vue'
import { settings } from './settings.ts'
import { ui, flashRefresh, toast } from './ui'
import {
  forumName,
  forumOf,
  rememberForum,
  rememberThread,
  rememberUser,
  threadForumOf,
  threadTitle,
  userName,
  type ForumRef
} from './library'
import type { ThreadCard } from '../lib/models'

const RATIO_KEY = 'tieba-desktop-proto.splitRatio'
export const MAX_THREAD_TABS = 20
let seq = 1

export type Pane = 'left' | 'right'
export type ViewName = 'home' | 'newtab' | 'forums' | 'bar' | 'thread' | 'search' | 'reading' | 'profile' | 'settings'

/** 标签页历史里的一条路由。 */
export interface Route {
  view: ViewName
  /** 吧页：吧 id（fid）。 */
  forumId?: number
  /** 吧页：只有吧名时（站内链接、搜索进来的）带着它，吧页自己换算 fid。 */
  forumName?: string
  threadId?: number
  /** 进帖子后定位到的页码 / 楼层 pid（站内链接带 pn / pid 时）。 */
  page?: number
  postId?: number
  /** 进帖子后跳到第几楼。 */
  floor?: number
  /** 进帖子后要高亮的楼中楼。没给 postId 时由阅读页查询父楼层。 */
  commentId?: number
  q?: string
  cat?: string
  channel?: string
  tab?: string
  section?: string
  scope?: string
  userId?: number
}

/** 拖动标签页时指针落点：标签栏的某个缝隙，或某个窗格的左 / 右半边。 */
export type DropOver =
  { kind: 'strip'; pane: Pane; index: number } | { kind: 'pane'; pane: Pane; half: 'left' | 'right' }

export interface Tab {
  id: string
  pane: Pane
  history: Route[]
  index: number
  active: boolean
  /** 由哪个标签页打开（子页在其根路由上按后退 = 回到打开它的页并关掉自己）。 */
  openerId: string | null
  /** 自增一次 = 让当前视图重新加载。 */
  reload: number
}

interface Workspace {
  tabs: Tab[]
  split: boolean
  ratio: number
  focused: Pane
  drag: { id: string; over: DropOver | null } | null
}

export function routeKey(r: Route | null): string {
  if (!r) return ''
  return [
    r.view,
    // 吧页按 id 和按吧名是两条不同的路由（后者进页面后才换算出 fid）
    r.forumId ?? '',
    r.forumName ?? '',
    r.threadId ?? '',
    r.page ?? '',
    r.floor ?? '',
    r.postId ?? '',
    // 同一层里高亮哪条楼中楼也是不同的路由
    r.commentId ?? '',
    // 用户主页按 uid 区分（同标签页里从一个用户点到另一个用户是换路由）
    r.userId ?? '',
    r.q ?? '',
    r.cat ?? '',
    r.channel ?? '',
    r.tab ?? '',
    r.scope ?? '',
    r.section ?? ''
  ].join('|')
}

export const current = (tab: Tab | null): Route | null => (tab ? (tab.history[tab.index] ?? null) : null)
export const isReader = (tab: Tab | null): boolean => !!tab && current(tab)?.view === 'thread'
export const otherPane = (pane: Pane): Pane => (pane === 'left' ? 'right' : 'left')

export function tabTitle(tab: Tab): string {
  const r = current(tab)
  if (!r) return t('新标签页', 'New tab')
  switch (r.view) {
    case 'home':
      return t('首页', 'Home')
    case 'newtab':
      return t('新标签页', 'New tab')
    case 'forums':
      return t('贴吧', 'Forums')
    case 'bar':
      return r.forumId !== undefined ? forumName(r.forumId) : (r.forumName ?? t('贴吧', 'Forum'))
    case 'thread':
      return threadTitle(r.threadId ?? 0)
    case 'search':
      return r.q ? `“${r.q}”` : t('搜索', 'Search')
    case 'reading':
      return t('阅读中心', 'Reading')
    case 'profile':
      return r.userId ? userName(r.userId) : t('我的', 'Profile')
    case 'settings':
      return t('设置', 'Settings')
    default:
      return t('新标签页', 'New tab')
  }
}

/** Tab "favicon": forum avatar when the tab is rooted in a forum, else an icon. */
export function tabIcon(tab: Tab): { kind: 'forum'; avatar: string } | { kind: 'icon'; name: string } {
  const root = tab.history[0]
  if (root && (root.view === 'bar' || root.view === 'thread')) {
    const fid = root.forumId ?? threadForumOf(root.threadId ?? 0)
    const forum = fid === undefined ? undefined : forumOf(fid)
    if (forum?.avatar) return { kind: 'forum', avatar: forum.avatar }
  }
  const map: Partial<Record<ViewName, string>> = {
    home: 'navHome',
    newtab: 'newTab',
    forums: 'navForums',
    search: 'search',
    reading: 'book',
    profile: 'navProfile',
    settings: 'navSettings'
  }
  return { kind: 'icon', name: (root && map[root.view]) || 'newTab' }
}

/* ---------- scroll memory (non-reactive, keyed by tab + route) ---------- */
const scrollMemo = new Map<string, number>()
const memoKey = (tabId: string, r: Route): string => `${tabId}|${routeKey(r)}`
export function saveScroll(tabId: string, r: Route, top: number): void {
  const key = memoKey(tabId, r)
  // PaneHost 在 closeTab 之后才收到切换通知，不能把刚清除的记录再写回来。
  if (!ws.tabs.some((t) => t.id === tabId && t.history.includes(r))) return
  if (top > 0) scrollMemo.set(key, top)
  else scrollMemo.delete(key)
}
export function loadScroll(tabId: string, r: Route): number {
  return scrollMemo.get(memoKey(tabId, r)) || 0
}
function forgetScroll(tabId: string): void {
  for (const k of scrollMemo.keys()) if (k.startsWith(`${tabId}|`)) scrollMemo.delete(k)
}

/* ---------- pane scroll registry ---------- */
const paneScrollers = new Map<Pane, HTMLElement>()
export function registerPaneScroller(pane: Pane, el: HTMLElement | null): void {
  if (el) paneScrollers.set(pane, el)
  else paneScrollers.delete(pane)
}
export function paneScrollerOf(pane: Pane = ws.focused): HTMLElement | null {
  return paneScrollers.get(pane) ?? null
}
export function scrollPaneToTop(pane: Pane = ws.focused): void {
  paneScrollers.get(pane)?.scrollTo({ top: 0, behavior: 'smooth' })
}

/* ---------- state ---------- */
function loadRatio(): number {
  const v = parseFloat(localStorage.getItem(RATIO_KEY) ?? '')
  return Number.isFinite(v) ? Math.min(0.75, Math.max(0.25, v)) : 0.5
}

export const ws = reactive<Workspace>({
  tabs: [
    {
      id: 'home',
      pane: 'left',
      history: [{ view: 'home' }],
      index: 0,
      active: true,
      openerId: null,
      reload: 0
    }
  ],
  split: false,
  ratio: loadRatio(),
  focused: 'left',
  drag: null
})

/* ---------- derived ---------- */
export const tabsIn = (pane: Pane): Tab[] => ws.tabs.filter((t) => t.pane === pane)
export const activeTab = (pane: Pane): Tab | null => ws.tabs.find((t) => t.pane === pane && t.active) ?? null
export const leftTabs = computed(() => tabsIn('left'))
export const rightTabs = computed(() => tabsIn('right'))
export const focusedTab = computed(() => activeTab(ws.focused))

function canGoBack(tab: Tab | null): boolean {
  if (!tab) return false
  if (tab.index > 0) return true
  // child tab at its root → Back returns to the opener and closes the child
  return !!(tab.openerId && tab.history.length === 1 && ws.tabs.some((t) => t.id === tab.openerId))
}
export const canBack = computed(() => canGoBack(focusedTab.value))
export const canForward = computed(
  () => !!focusedTab.value && focusedTab.value.index < focusedTab.value.history.length - 1
)

/* ---------- tab lifecycle ---------- */
// 两个窗格共用名额。已在读帖的标签切换帖子不会增加占用。
function canShow(route: Route, tab: Tab | null = null): boolean {
  if (route.view !== 'thread' || isReader(tab) || ws.tabs.filter(isReader).length < MAX_THREAD_TABS) return true
  const message = t(
    `已打开 ${MAX_THREAD_TABS} 个帖子标签页，请先关闭一个再打开新帖`,
    `You have ${MAX_THREAD_TABS} thread tabs open. Close one to open another.`
  )
  if (!ui.toasts.some((item) => item.text === message)) toast(message, { icon: 'info' })
  return false
}

function makeTab(pane: Pane, route: Route, extra: Partial<Tab> = {}): Tab {
  return {
    id: `t${seq++}`,
    pane,
    history: [route],
    index: 0,
    active: false,
    openerId: null,
    reload: 0,
    ...extra
  }
}

function endIndexOfPane(pane: Pane): number {
  const list = tabsIn(pane)
  if (list.length) return ws.tabs.indexOf(list[list.length - 1] ?? list[0]!) + 1
  if (pane === 'left') {
    const r = ws.tabs.findIndex((t) => t.pane === 'right')
    return r === -1 ? ws.tabs.length : r
  }
  return ws.tabs.length
}

export function activateTab(id: string, { focus = true } = {}): void {
  const tab = ws.tabs.find((t) => t.id === id)
  if (!tab) return
  for (const t of ws.tabs) if (t.pane === tab.pane) t.active = t === tab
  if (focus) ws.focused = tab.pane
}

export function focusPane(pane: Pane): void {
  if (tabsIn(pane).some((t) => t.active)) ws.focused = pane
}

interface CreateOptions {
  activate?: boolean
  focus?: boolean
  index?: number
  openerId?: string | null
}

export function createTab(
  pane: Pane,
  route: Route,
  { activate = true, focus = true, index = -1, openerId = null }: CreateOptions = {}
): Tab | null {
  if (!canShow(route)) return null
  const tab = makeTab(pane, route, { openerId })
  if (index < 0) {
    const act = activeTab(pane)
    const gi = act ? ws.tabs.indexOf(act) + 1 : endIndexOfPane(pane)
    ws.tabs.splice(gi, 0, tab)
  } else {
    const list = tabsIn(pane)
    const pos = Math.max(0, Math.min(index, list.length))
    ws.tabs.splice(pos < list.length ? ws.tabs.indexOf(list[pos]!) : endIndexOfPane(pane), 0, tab)
  }
  if (activate) activateTab(tab.id, { focus })
  return tab
}

export function closeTab(id: string): void {
  const i = ws.tabs.findIndex((t) => t.id === id)
  if (i < 0) return
  const tab = ws.tabs[i]
  if (!tab) return
  const { pane } = tab
  const wasActive = tab.active
  ws.tabs.splice(i, 1)
  forgetScroll(id)
  const rest = tabsIn(pane)
  if (!rest.length) {
    // the right pane is never kept empty: closing its last tab ends the split
    if (pane === 'right') {
      ws.split = false
      ws.focused = 'left'
    }
    return
  }
  if (wasActive) {
    const next = ws.tabs[i] && ws.tabs[i].pane === pane ? ws.tabs[i] : rest[rest.length - 1]
    if (next) activateTab(next.id)
  }
}

export function closeOthers(id: string): void {
  const tab = ws.tabs.find((t) => t.id === id)
  if (!tab) return
  for (const t of tabsIn(tab.pane)) if (t !== tab) closeTab(t.id)
  activateTab(id)
}

export function duplicateTab(id: string): void {
  const tab = ws.tabs.find((t) => t.id === id)
  if (!tab) return
  const route = current(tab)
  if (route) createTab(tab.pane, route, { activate: true, index: tabsIn(tab.pane).indexOf(tab) + 1 })
}

export function newTab(pane: Pane = ws.focused): Tab | null {
  return createTab(pane, { view: 'newtab' }, { activate: true })
}

/**
 * Move a tab (reorder inside a pane or move across panes). `index` is the
 * insertion position within the destination pane's tab list (-1 = append).
 */
export function moveTab(id: string, toPane: Pane, index: number, { activate = false } = {}): boolean {
  const tab = ws.tabs.find((t) => t.id === id)
  if (!tab) return false
  const from = tab.pane
  if (toPane === 'right' && !ws.split) ws.split = true
  const wasActive = tab.active
  const follow = wasActive && ws.focused === from
  const oldPos = tabsIn(from).indexOf(tab)
  ws.tabs.splice(ws.tabs.indexOf(tab), 1)
  tab.pane = toPane
  const list = tabsIn(toPane)
  let pos = index < 0 || index > list.length ? list.length : index
  if (from === toPane && pos > oldPos) pos -= 1
  pos = Math.max(0, Math.min(pos, list.length))
  ws.tabs.splice(pos < list.length ? ws.tabs.indexOf(list[pos]!) : endIndexOfPane(toPane), 0, tab)

  const siblings = tabsIn(from)
  if (from !== toPane && siblings.length && !siblings.some((t) => t.active)) {
    const sibling = siblings[Math.min(oldPos, siblings.length - 1)]
    if (sibling) sibling.active = true
  }
  if (activate) activateTab(tab.id)
  else {
    if (follow) ws.focused = toPane
    // the destination pane keeps its own active tab; only take over if it has none
    const other = tabsIn(toPane).filter((t) => t !== tab)
    if (from !== toPane && other.some((t) => t.active)) tab.active = false
  }
  if (!tabsIn(toPane).some((t) => t.active)) tab.active = true
  // dragging the last right-hand tab over to the left ends the split (the left
  // pane may stay empty while the split is on, but the right one is never shown empty)
  if (from === 'right' && !siblings.length) {
    ws.split = false
    if (ws.focused === 'right') ws.focused = 'left'
  }
  return true
}

/* ---------- navigation ---------- */
interface NavigateOptions {
  pane?: Pane
  tabId?: string
  replace?: boolean
  focus?: boolean
  activate?: boolean
}

export function navigate(
  route: Route,
  { pane = ws.focused, tabId, replace = false, focus = true, activate = true }: NavigateOptions = {}
): Tab | null {
  const tab = tabId ? ws.tabs.find((t) => t.id === tabId) : activeTab(pane)
  if (!tab) return createTab(pane, route, { activate, focus })
  if (!canShow(route, tab)) return null
  if (routeKey(current(tab)) === routeKey(route)) {
    // 关闭楼中楼后再点同一通知，重新定位但不增加后退记录。
    if (route.commentId || route.postId) tab.history[tab.index] = route
    if (activate) activateTab(tab.id, { focus })
    return tab
  }
  if (replace) {
    scrollMemo.delete(memoKey(tab.id, tab.history[tab.index]!))
    tab.history[tab.index] = route
  } else {
    for (const discarded of tab.history.slice(tab.index + 1)) scrollMemo.delete(memoKey(tab.id, discarded))
    tab.history = [...tab.history.slice(0, tab.index + 1), route]
    tab.index = tab.history.length - 1
  }
  if (activate) activateTab(tab.id, { focus })
  return tab
}

function goTo(tab: Tab | null, index: number): boolean {
  if (!tab || index < 0 || index >= tab.history.length) return false
  if (!canShow(tab.history[index]!, tab)) return false
  tab.index = index
  activateTab(tab.id)
  return true
}

export function back(pane: Pane = ws.focused): boolean {
  const tab = activeTab(pane)
  if (!tab) return false
  if (tab.index > 0) return goTo(tab, tab.index - 1)
  if (tab.openerId && tab.history.length === 1) {
    const opener = ws.tabs.find((t) => t.id === tab.openerId)
    if (opener) {
      activateTab(opener.id)
      closeTab(tab.id)
      return true
    }
  }
  return false
}

export function forward(pane: Pane = ws.focused): boolean {
  const tab = activeTab(pane)
  return !!tab && goTo(tab, tab.index + 1)
}

export function reload(pane: Pane = ws.focused): void {
  const tab = activeTab(pane)
  if (!tab) return
  tab.reload++
  flashRefresh()
}

/** Rail items: reuse a tab rooted in that view (jump to its first entry), else create one. */
export function navTo(view: ViewName, params: Partial<Route> = {}): Tab | null {
  const pane = ws.focused
  const cands = ws.tabs.filter((t) => t.history[0]?.view === view)
  const tab = cands.find((t) => t.pane === pane) ?? cands[0]
  if (tab) {
    if (Object.keys(params).length) return navigate({ view, ...params }, { tabId: tab.id })
    return goTo(tab, 0) ? tab : null
  }
  return createTab(pane, { view, ...params }, { activate: true })
}

/** Rail "我的贴吧": bring back a tab rooted in that bar, else open it in place. */
export function openBar(forumId: number): Tab | null {
  const rooted = ws.tabs.find((t) => t.history[0]?.view === 'bar' && t.history[0].forumId === forumId)
  if (rooted) {
    activateTab(rooted.id)
    return rooted
  }
  return navigate({ view: 'bar', forumId })
}

export function openSearch(q: string, cat?: string): Tab | null {
  return navigate({ view: 'search', q: q || '', cat: cat || 'all' })
}

/** 鼠标与键盘共用同一套打开方式。 */
export function threadClick(e: MouseEvent | KeyboardEvent) {
  return { ctrl: e.ctrlKey || e.metaKey, shift: e.shiftKey, middle: 'button' in e && e.button === 1 }
}

interface OpenOptions {
  pane?: Pane
  ctrl?: boolean
  shift?: boolean
  middle?: boolean
}

interface OpenThreadOptions extends OpenOptions {
  page?: number
  floor?: number
  /** 定位到某一层（搜索命中、通知定位、回复列表）。 */
  postId?: number
  /** 定位后高亮那一层里的某条楼中楼，并打开楼中楼面板。 */
  commentId?: number
}

/**
 * 帖子和选择跟随帖子偏好的吧入口共用。
 *   Ctrl  → new tab (active)
 *   Shift / middle → the other pane (side open)
 *   普通点击遵循设置。「当前页」保留手动分屏时的列表与阅读页联动。
 */
function openByPreference(
  route: Route,
  { pane = ws.focused, ctrl, shift, middle }: OpenOptions
): 'new' | 'side' | 'inplace' | 'blocked' {
  if (ctrl) return createTab(pane, route) ? 'new' : 'blocked'
  if (shift || middle || settings.threadOpenMode === 'split') {
    return openSide(route, { fromPane: pane }) ? 'side' : 'blocked'
  }
  const tab = activeTab(pane)
  if (settings.threadOpenMode === 'tab') {
    return createTab(pane, route, { openerId: tab?.id }) ? 'new' : 'blocked'
  }
  if (route.view === 'thread' && ws.split && tab && !isReader(tab)) {
    const ot = activeTab(otherPane(pane))
    if (ot && isReader(ot)) {
      navigate(route, { pane: otherPane(pane), focus: false })
      return 'side'
    }
  }
  return navigate(route, { pane }) ? 'inplace' : 'blocked'
}

export function openThread(threadId: number, options: OpenThreadOptions = {}) {
  const { page, floor, postId, commentId } = options
  return openByPreference({ view: 'thread', threadId, page, floor, postId, commentId }, options)
}

/** 从内容列表进吧，不改变左侧导航 openBar 的标签复用规则。 */
export function openForumByPreference(forum: ForumRef, options: OpenOptions = {}) {
  const forumName = forum.name && forum.name !== '?' ? forum.name : undefined
  if (forumName) rememberForum(forum)
  return openByPreference({ view: 'bar', forumId: forum.id, forumName }, options)
}

/** 打开用户主页：先把名字登记进缓存（标签页要用），再导航。Ctrl → 新标签页，Shift / 中键 → 另一侧窗格。 */
export function openUser(
  userId: number,
  name = '',
  portrait = '',
  { pane = ws.focused, ctrl = false, shift = false, middle = false }: OpenThreadOptions = {}
): void {
  if (userId) rememberUser({ id: userId, name, portrait })
  const route: Route = { view: 'profile', userId: userId || undefined }
  if (ctrl) createTab(pane, route, { activate: true })
  else if (shift || middle) openSide(route, { fromPane: pane })
  else navigate(route, { pane })
}

/** 从列表卡片打开帖子：先把标题 / 所在吧登记进缓存（标签页要用），再导航。 */
export function openThreadCard(card: ThreadCard, options: OpenThreadOptions = {}) {
  rememberForum(card.forum)
  rememberThread(card.id, card.title || card.summary, card.forum.id)
  return openThread(card.id, options)
}

/** Send a route to the other pane (creates the split if needed). Focus stays put. */
export function openSide(route: Route, { fromPane = ws.focused, newTab: asNewTab = false } = {}): boolean {
  const target = otherPane(fromPane)
  const ot = activeTab(target)
  if (isReader(ot) && !asNewTab) return !!navigate(route, { pane: target, focus: false })
  if (!createTab(target, route, { focus: false })) return false
  if (!ws.split) enableSplit()
  return true
}

/* ---------- split ---------- */
export function enableSplit(): void {
  if (ws.tabs.length) ws.split = true
}

/** Closing the split = merging: every right tab becomes a left tab. */
export function closeSplit(): void {
  if (!ws.split) return
  // keep whichever tab is visible: the focused pane's, else the other pane's
  const first: Pane = ws.focused === 'right' ? 'right' : 'left'
  const keep = activeTab(first) ?? activeTab(otherPane(first))
  for (const t of tabsIn('right')) t.pane = 'left'
  ws.split = false
  ws.focused = 'left'
  for (const t of ws.tabs) t.active = t === keep
}

export function toggleSplit(): void {
  if (!ws.tabs.length) return
  if (ws.split) closeSplit()
  else {
    enableSplit()
    ui.popover = 'split'
  }
}

/* When the split picker is dismissed without choosing anything, give the right
   pane a launcher tab so it never sits empty. */
watch(
  () => ui.popover,
  (now, before) => {
    if (before === 'split' && now !== 'split' && ws.split && !tabsIn('right').length) {
      createTab('right', { view: 'newtab' }, { activate: true, focus: false })
    }
  }
)

export function swapPanes(): void {
  if (!ws.split) return
  for (const t of ws.tabs) t.pane = otherPane(t.pane)
  ws.focused = otherPane(ws.focused)
  setRatio(1 - ws.ratio)
}

export function setRatio(r: number): void {
  ws.ratio = Math.min(0.75, Math.max(0.25, Math.round(r * 100) / 100))
  try {
    localStorage.setItem(RATIO_KEY, String(ws.ratio))
  } catch {
    /* ignore */
  }
}

export function resetRatio(): void {
  setRatio(0.5)
}

export function activeRoute(pane: Pane): Route | null {
  return current(activeTab(pane))
}

/** Is the focused tab's current route in the given view? (rail highlight) */
export function focusedView(): ViewName | undefined {
  return current(focusedTab.value)?.view
}
