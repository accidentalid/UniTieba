/* ==========================================================================
   Workspace store — unified Edge-style tab strip, two panes, per-tab history.

   Navigation model (browser-like):
   · one `tabs` array; each tab belongs to a pane ('left' | 'right') and owns a
     history stack. Clicking things navigates the active tab in place, so the
     titlebar Back / Forward always work and restore scroll position.
   · new tabs are only created on explicit actions (Ctrl+click, "+", drag to a
     pane) or via the "open threads in new tab" setting.
   · the split is a property of the window: turning it on reveals a second pane;
     "side open" (hover ⫿ / Shift+click / middle-click) targets the other pane.
   · when the split is on and the other pane is showing a thread, clicking a
     thread in this pane updates that thread (list ⇄ reader master/detail).
   ========================================================================== */
import { reactive, computed, watch } from 'vue'
import { FORUMS, THREADS } from '../lib/data.js'
import { settings } from './settings.js'
import { ui, flashRefresh } from './ui'

const RATIO_KEY = 'tieba-desktop-proto.splitRatio'
let seq = 1

const forumMap = Object.fromEntries(FORUMS.map((f) => [f.id, f]))
const threadMap = Object.fromEntries(THREADS.map((t) => [t.id, t]))

export function routeKey(r) {
  if (!r) return ''
  return [
    r.view,
    r.forumId || '',
    r.threadId || '',
    r.q || '',
    r.cat || '',
    r.channel || '',
    r.tab || '',
    r.scope || ''
  ].join('|')
}

export const current = (tab) => (tab ? tab.history[tab.index] : null)
export const isReader = (tab) => !!tab && current(tab).view === 'thread'
export const otherPane = (pane) => (pane === 'left' ? 'right' : 'left')

export function tabTitle(tab) {
  const r = current(tab)
  switch (r.view) {
    case 'home':
      return '首页'
    case 'newtab':
      return '新标签页'
    case 'forums':
      return '贴吧'
    case 'bar':
      return forumMap[r.forumId]?.displayName || '贴吧'
    case 'thread':
      return threadMap[r.threadId]?.title || '帖子'
    case 'search':
      return r.q ? `“${r.q}”` : '搜索'
    case 'profile':
      return r.userId ? '用户' : '我的'
    case 'settings':
      return '设置'
    default:
      return '新标签页'
  }
}

/** Tab "favicon": forum avatar when the tab is rooted in a forum, else an icon. */
export function tabIcon(tab) {
  const root = tab.history[0]
  if (root.view === 'bar' || root.view === 'thread') {
    const fid = root.forumId || threadMap[root.threadId]?.forumId
    if (forumMap[fid]) return { kind: 'forum', avatar: forumMap[fid].avatar }
  }
  const map = {
    home: 'navHome',
    newtab: 'newTab',
    forums: 'navForums',
    search: 'search',
    profile: 'navProfile',
    settings: 'navSettings'
  }
  return { kind: 'icon', name: map[root.view] || 'newTab' }
}

/* ---------- scroll memory (non-reactive, keyed by tab + route) ---------- */
const scrollMemo = new Map()
const memoKey = (tabId, r) => `${tabId}|${routeKey(r)}`
export function saveScroll(tabId, r, top) {
  scrollMemo.set(memoKey(tabId, r), top)
}
export function loadScroll(tabId, r) {
  return scrollMemo.get(memoKey(tabId, r)) || 0
}
function forgetScroll(tabId) {
  for (const k of scrollMemo.keys()) if (k.startsWith(`${tabId}|`)) scrollMemo.delete(k)
}

/* ---------- state ---------- */
function loadRatio() {
  const v = parseFloat(localStorage.getItem(RATIO_KEY))
  return Number.isFinite(v) ? Math.min(0.75, Math.max(0.25, v)) : 0.5
}

export const ws = reactive({
  tabs: [
    {
      id: 'home',
      pane: 'left',
      history: [{ view: 'home', channel: 'following' }],
      index: 0,
      active: true,
      openerId: null,
      reload: 0
    }
  ],
  split: false,
  ratio: loadRatio(),
  focused: 'left',
  drag: null // { id, over: { kind: 'strip', pane, index } | { kind: 'pane', pane, half } | null }
})

/* ---------- derived ---------- */
export const tabsIn = (pane) => ws.tabs.filter((t) => t.pane === pane)
export const activeTab = (pane) => ws.tabs.find((t) => t.pane === pane && t.active) || null
export const leftTabs = computed(() => tabsIn('left'))
export const rightTabs = computed(() => tabsIn('right'))
export const focusedTab = computed(() => activeTab(ws.focused))

function canGoBack(tab) {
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
function makeTab(pane, route, extra) {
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

function endIndexOfPane(pane) {
  const list = tabsIn(pane)
  if (list.length) return ws.tabs.indexOf(list[list.length - 1]) + 1
  if (pane === 'left') {
    const r = ws.tabs.findIndex((t) => t.pane === 'right')
    return r === -1 ? ws.tabs.length : r
  }
  return ws.tabs.length
}

export function activateTab(id, { focus = true } = {}) {
  const tab = ws.tabs.find((t) => t.id === id)
  if (!tab) return
  for (const t of ws.tabs) if (t.pane === tab.pane) t.active = t === tab
  if (focus) ws.focused = tab.pane
}

export function focusPane(pane) {
  if (tabsIn(pane).some((t) => t.active)) ws.focused = pane
}

export function createTab(pane, route, { activate = true, focus = true, index = -1, ...extra } = {}) {
  const tab = makeTab(pane, route, extra)
  if (index < 0) {
    const act = activeTab(pane)
    const gi = act ? ws.tabs.indexOf(act) + 1 : endIndexOfPane(pane)
    ws.tabs.splice(gi, 0, tab)
  } else {
    const list = tabsIn(pane)
    const pos = Math.max(0, Math.min(index, list.length))
    ws.tabs.splice(pos < list.length ? ws.tabs.indexOf(list[pos]) : endIndexOfPane(pane), 0, tab)
  }
  if (activate) activateTab(tab.id, { focus })
  return tab
}

export function closeTab(id) {
  const i = ws.tabs.findIndex((t) => t.id === id)
  if (i < 0) return
  const tab = ws.tabs[i]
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
    activateTab(next.id)
  }
}

export function closeOthers(id) {
  const tab = ws.tabs.find((t) => t.id === id)
  if (!tab) return
  for (const t of tabsIn(tab.pane)) if (t !== tab) closeTab(t.id)
  activateTab(id)
}

export function duplicateTab(id) {
  const tab = ws.tabs.find((t) => t.id === id)
  if (!tab) return
  createTab(tab.pane, current(tab), { activate: true, index: tabsIn(tab.pane).indexOf(tab) + 1 })
}

export function newTab(pane = ws.focused) {
  return createTab(pane, { view: 'newtab' }, { activate: true })
}

/**
 * Move a tab (reorder inside a pane or move across panes). `index` is the
 * insertion position within the destination pane's tab list (-1 = append).
 */
export function moveTab(id, toPane, index, { activate = false } = {}) {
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
  ws.tabs.splice(pos < list.length ? ws.tabs.indexOf(list[pos]) : endIndexOfPane(toPane), 0, tab)

  const siblings = tabsIn(from)
  if (from !== toPane && siblings.length && !siblings.some((t) => t.active)) {
    siblings[Math.min(oldPos, siblings.length - 1)].active = true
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
export function navigate(route, { pane = ws.focused, tabId, replace = false, focus = true, activate = true } = {}) {
  let tab = tabId ? ws.tabs.find((t) => t.id === tabId) : activeTab(pane)
  if (!tab) tab = createTab(pane, route, { activate: false })
  if (routeKey(current(tab)) === routeKey(route)) {
    if (activate) activateTab(tab.id, { focus })
    return tab
  }
  if (replace) {
    tab.history[tab.index] = route
  } else {
    tab.history = [...tab.history.slice(0, tab.index + 1), route]
    tab.index = tab.history.length - 1
  }
  if (activate) activateTab(tab.id, { focus })
  return tab
}

function goTo(tab, index) {
  if (!tab || index < 0 || index >= tab.history.length) return false
  tab.index = index
  activateTab(tab.id)
  return true
}

export function back(pane = ws.focused) {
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

export function forward(pane = ws.focused) {
  const tab = activeTab(pane)
  return !!tab && goTo(tab, tab.index + 1)
}

export function reload(pane = ws.focused) {
  const tab = activeTab(pane)
  if (!tab) return
  tab.reload++
  flashRefresh()
}

/** Rail items: reuse a tab rooted in that view (jump to its first entry), else create one. */
export function navTo(view, params = {}) {
  const pane = ws.focused
  const cands = ws.tabs.filter((t) => t.history[0].view === view)
  const tab = cands.find((t) => t.pane === pane) || cands[0]
  if (tab) {
    if (Object.keys(params).length) navigate({ view, ...params }, { tabId: tab.id })
    else goTo(tab, 0)
    return tab
  }
  return createTab(pane, { view, ...params }, { activate: true })
}

/** Rail "我的贴吧": bring back a tab rooted in that bar, else open it in place. */
export function openBar(forumId) {
  const rooted = ws.tabs.find((t) => t.history[0].view === 'bar' && t.history[0].forumId === forumId)
  if (rooted) {
    activateTab(rooted.id)
    return rooted
  }
  return navigate({ view: 'bar', forumId })
}

export function openSearch(q, cat) {
  return navigate({ view: 'search', q: q || '', cat: cat || 'all' })
}

/**
 * Open a thread from `pane`.
 *   Ctrl  → new tab (active)
 *   Shift / middle → the other pane (side open)
 *   plain → in place; but when the split is on, this pane is a list and the
 *           other pane is a reader → update the reader (master/detail)
 */
export function openThread(threadId, { pane = ws.focused, ctrl = false, shift = false, middle = false, floor } = {}) {
  const route = { view: 'thread', threadId, floor }
  if (ctrl) {
    createTab(pane, route, { activate: true })
    return 'new'
  }
  if (shift || middle) {
    openSide(route, { fromPane: pane })
    return 'side'
  }
  const tab = activeTab(pane)
  if (settings.openThreadsInNewTab) {
    createTab(pane, route, { activate: true, openerId: tab ? tab.id : null })
    return 'new'
  }
  if (ws.split && tab && !isReader(tab)) {
    const ot = activeTab(otherPane(pane))
    if (ot && isReader(ot)) {
      navigate(route, { pane: otherPane(pane), focus: false })
      return 'side'
    }
  }
  navigate(route, { pane })
  return 'inplace'
}

/** Send a route to the other pane (creates the split if needed). Focus stays put. */
export function openSide(route, { fromPane = ws.focused, newTab: asNewTab = false } = {}) {
  const target = otherPane(fromPane)
  if (!ws.split) enableSplit()
  const ot = activeTab(target)
  if (!ot || !isReader(ot) || asNewTab) createTab(target, route, { activate: true, focus: false })
  else navigate(route, { pane: target, focus: false })
}

/* ---------- split ---------- */
export function enableSplit() {
  if (ws.tabs.length) ws.split = true
}

/** Closing the split = merging: every right tab becomes a left tab. */
export function closeSplit() {
  if (!ws.split) return
  // keep whichever tab is visible: the focused pane's, else the other pane's
  const first = ws.focused === 'right' ? 'right' : 'left'
  const keep = activeTab(first) || activeTab(otherPane(first))
  for (const t of tabsIn('right')) t.pane = 'left'
  ws.split = false
  ws.focused = 'left'
  for (const t of ws.tabs) t.active = t === keep
}

export function toggleSplit() {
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

export function swapPanes() {
  if (!ws.split) return
  for (const t of ws.tabs) t.pane = otherPane(t.pane)
  ws.focused = otherPane(ws.focused)
  setRatio(1 - ws.ratio)
}

export function setRatio(r) {
  ws.ratio = Math.min(0.75, Math.max(0.25, Math.round(r * 100) / 100))
  try {
    localStorage.setItem(RATIO_KEY, String(ws.ratio))
  } catch {
    /* ignore */
  }
}

export function resetRatio() {
  setRatio(0.5)
}

export function activeRoute(pane) {
  return current(activeTab(pane))
}

/** Is the focused tab's current route in the given view? (rail highlight) */
export function focusedView() {
  return current(focusedTab.value)?.view
}
