import { computed, nextTick, onMounted, onUnmounted, reactive, ref, watch, toRefs } from 'vue'
import { errorMessage } from '../lib/api.ts'
import { t } from '../lib/i18n.ts'
import { connect, hover, nativeMini, notify } from './bridge.ts'
import {
  defaultPreferences,
  mergeItems,
  pageTitle,
  sameDestination,
  type Channel,
  type ComposerState,
  type DockState,
  type Cursor,
  type MiniContext,
  type MiniItem,
  type MiniRoute
} from './model.ts'

interface View {
  route: MiniRoute
  title: string
  forum: string
  items: MiniItem[]
  top: number
  next?: Cursor
  previous?: Cursor
  loading: boolean
  error: string
}
interface Tab {
  id: number
  stack: View[]
  index: number
}
const home: MiniRoute = { kind: 'feed', channel: 'hot' }

function makeView(route: MiniRoute): View {
  return reactive({
    route,
    title: pageTitle(route),
    forum: route.kind === 'forum' ? route.name : '',
    items: [],
    top: 0,
    loading: false,
    error: ''
  })
}
function topView(tab: Tab) {
  return tab.stack[tab.index]!
}
function scroller() {
  return document.querySelector<HTMLElement>('[data-mini-scroll]')
}

export function useMini() {
  let serial = 0
  let epoch = 0
  let lastLaunch = 0
  let seq = 0
  function tabFor(route: MiniRoute): Tab {
    return { id: ++serial, stack: [makeView(route)], index: 0 }
  }
  const tabs = ref<Tab[]>([tabFor(home)])
  const activeId = ref(tabs.value[0]!.id)
  const tab = computed(() => tabs.value.find((item) => item.id === activeId.value) ?? tabs.value[0]!)
  const view = computed(() => topView(tab.value))
  const prefs = reactive({ ...defaultPreferences })
  const loggedIn = ref(false)
  const replySetting = ref(false)
  const replyEnabled = computed(
    () => replySetting.value && view.value.route.kind === 'thread' && !!view.value.forum && view.value.items.length > 0
  )
  const threadId = computed(() => (view.value.route.kind === 'thread' ? view.value.route.tid : 0))
  const text = ref('')
  const sending = ref(false)
  const replyNotice = ref('')
  const pinned = ref(false)
  const hidden = ref(false)
  const docked = ref(false)
  const dockEdge = ref<DockState['edge']>()
  const bridge = connect(applyContext, onDock, onComposer)
  let saveTimer = 0
  let hideTimer = 0
  let prefTimer = 0
  let startup = 0
  let inside = false
  let lastMark = ''

  function fail(err: unknown) {
    view.value.error = errorMessage(err)
  }
  function onComposer(state: ComposerState) {
    if (state.tid !== threadId.value || !replyEnabled.value || !loggedIn.value) return
    text.value = state.draft
    sending.value = state.sending
    replyNotice.value = state.notice
    if (state.postId && view.value.route.kind === 'thread') {
      view.value.route.postId = state.postId
      void load(view.value)
    }
  }
  watch([view, replyEnabled, loggedIn], () => {
    text.value = ''
    sending.value = false
    replyNotice.value = ''
    if (replySetting.value && loggedIn.value)
      void notify({ type: 'select-thread', epoch, tid: replyEnabled.value ? threadId.value : 0 }).catch(fail)
  })
  const draft = computed({
    get: () => text.value,
    set(value: string) {
      if (sending.value || !loggedIn.value || !replyEnabled.value) return
      replyNotice.value = ''
      text.value = value
      void notify({ type: 'draft', epoch, tid: threadId.value, content: value }).catch(fail)
    }
  })
  async function submitReply() {
    if (!replyEnabled.value || !loggedIn.value || sending.value || !text.value.trim()) return
    const tid = threadId.value
    const owner = epoch
    sending.value = true
    replyNotice.value = ''
    try {
      await notify({ type: 'reply', epoch, tid, content: text.value })
    } catch (err) {
      if (owner !== epoch || tid !== threadId.value) return
      sending.value = false
      replyNotice.value = errorMessage(err)
    }
  }
  function savePosition() {
    clearTimeout(saveTimer)
    const el = scroller()
    if (!el || docked.value || !el.clientHeight) return
    const v = view.value
    v.top = el.scrollTop
    if (v.route.kind !== 'thread' || !v.items.length) return
    const top = el.getBoundingClientRect().top + 12
    const first = Array.from(el.querySelectorAll<HTMLElement>('[data-mini-id]')).find(
      (row) => row.getBoundingClientRect().bottom > top
    )
    const item = v.items.find((row) => row.id === Number(first?.dataset.miniId))
    if (!item?.floor) return
    v.route.postId = item.id
    const mark = v.route.tid + '-' + item.id
    if (mark === lastMark) return
    lastMark = mark
    void notify({ type: 'progress', epoch, seq: ++seq, tid: v.route.tid, postId: item.id, floor: item.floor }).catch(
      fail
    )
  }
  function onScroll(event: Event) {
    if (event.target !== scroller() || docked.value) return
    clearTimeout(saveTimer)
    saveTimer = window.setTimeout(savePosition, 220)
  }
  async function restore(v: View) {
    await nextTick()
    const el = scroller()
    if (v === view.value && el && !docked.value) el.scrollTop = v.top
  }
  async function load(v: View, mode: 'first' | 'more' | 'previous' | 'refresh' = 'first') {
    if (v.loading) return
    const older = mode === 'previous'
    const cursor = older ? v.previous : mode === 'more' ? v.next : undefined
    if ((older || mode === 'more') && !cursor) return
    if (v === view.value && mode === 'refresh') savePosition()
    const anchor = v.route.kind === 'thread' ? v.route.postId : undefined
    v.loading = true
    v.error = ''
    try {
      const page = await bridge.load({ route: v.route, cursor, refresh: mode === 'refresh' })
      v.title = page.title
      v.forum = page.forum
      const el = v === view.value ? scroller() : null
      const height = el?.scrollHeight ?? 0
      const oldTop = el?.scrollTop ?? v.top
      if (!cursor) {
        v.items = mergeItems([], page.items)
        v.top = 0
      } else if (older) v.items = mergeItems(page.items, v.items)
      else v.items = mergeItems(v.items, page.items)
      if (!cursor || older) v.previous = page.previous
      if (!cursor || !older) v.next = page.next
      v.loading = false
      await nextTick()
      if (view.value !== v || docked.value || !el) return
      if (older) el.scrollTop = oldTop + el.scrollHeight - height
      else if (!cursor) {
        el.scrollTop = 0
        if (anchor) {
          const row = el.querySelector<HTMLElement>('[data-mini-id="' + anchor + '"]')
          if (row) el.scrollTop = row.getBoundingClientRect().top - el.getBoundingClientRect().top
        }
      }
      v.top = el.scrollTop
    } catch (err) {
      v.error = errorMessage(err)
    } finally {
      v.loading = false
    }
  }
  function go(route: MiniRoute) {
    savePosition()
    const target = makeView(route)
    const current = tab.value
    current.stack.splice(current.index + 1, Infinity, target)
    if (current.stack.length > 16) current.stack.shift()
    current.index = current.stack.length - 1
    void restore(target)
    void load(target)
  }
  function move(delta: number) {
    const target = tab.value.stack[tab.value.index + delta]
    if (!target) return
    savePosition()
    tab.value.index += delta
    void restore(target)
  }
  function select(id: number) {
    if (!tabs.value.some((t) => t.id === id) || id === activeId.value) return
    savePosition()
    activeId.value = id
    void restore(view.value)
  }
  function add(route: MiniRoute) {
    savePosition()
    const added = tabFor(route)
    tabs.value.push(added)
    activeId.value = added.id
    void restore(view.value)
    void load(view.value)
  }
  function closeTab(id: number) {
    const index = tabs.value.findIndex((item) => item.id === id)
    if (index === -1) return
    if (tabs.value.length === 1) {
      close()
      return
    }
    if (activeId.value === id) select((tabs.value[index + 1] ?? tabs.value[index - 1])!.id)
    tabs.value.splice(index, 1)
  }
  function launch(route: MiniRoute) {
    const found = tabs.value.find((item) => sameDestination(topView(item).route, route))
    if (!found) {
      add(route)
      return
    }
    select(found.id)
    if (
      route.kind === 'thread' &&
      route.postId &&
      view.value.route.kind === 'thread' &&
      view.value.route.postId !== route.postId
    ) {
      tab.value.stack[tab.value.index] = makeView(route)
      void load(view.value)
    }
  }
  function applyContext(ctx: MiniContext) {
    clearTimeout(startup)
    const reset = epoch !== ctx.epoch
    epoch = ctx.epoch
    loggedIn.value = ctx.loggedIn
    replySetting.value = ctx.replyEnabled
    const root = document.documentElement
    root.dataset.theme = ctx.dark ? 'dark' : 'light'
    for (const [key, val] of Object.entries({
      '--accent-rgb': ctx.accent,
      '--on-accent': ctx.foreground,
      '--accent-tint': ctx.tint
    })) {
      if (val) root.style.setProperty(key, val)
    }
    if (reset) {
      clearTimeout(saveTimer)
      lastMark = ''
      Object.assign(prefs, ctx.prefs)
      tabs.value = [tabFor(ctx.open?.route ?? home)]
      activeId.value = tabs.value[0]!.id
      void load(view.value)
    }
    if (ctx.open && ctx.open.id > lastLaunch) {
      lastLaunch = ctx.open.id
      hidden.value = false
      if (!reset) launch(ctx.open.route)
    }
  }
  function wake() {
    clearTimeout(hideTimer)
    hidden.value = false
    inside = true
    hover(true)
  }
  function leave() {
    inside = false
    clearTimeout(hideTimer)
    hideTimer = window.setTimeout(() => {
      if (inside || docked.value) return
      savePosition()
      if (prefs.stealth) hidden.value = true
      hover(false)
    }, 300)
  }
  function onDock(state: DockState) {
    dockEdge.value = state.edge
    docked.value = state.docked
    hidden.value = false
    if (!state.docked) void restore(view.value)
  }
  function dragOver(e: DragEvent) {
    if (!e.dataTransfer?.types.includes('application/x-unitieba-thread')) return
    e.preventDefault()
    e.dataTransfer.dropEffect = 'copy'
    if (hidden.value || docked.value) wake()
  }
  function drop(e: DragEvent) {
    e.preventDefault()
    const tid = Number(e.dataTransfer?.getData('application/x-unitieba-thread'))
    if (Number.isSafeInteger(tid) && tid > 0) launch({ kind: 'thread', tid })
  }
  function storePrefs() {
    clearTimeout(prefTimer)
    void notify({ type: 'prefs', prefs: { ...prefs }, epoch }).catch(fail)
  }
  watch(prefs, () => {
    if (!prefs.stealth) hidden.value = false
    clearTimeout(prefTimer)
    prefTimer = window.setTimeout(storePrefs, 130)
  })
  function toMain() {
    savePosition()
    if (!nativeMini) {
      window.location.href = './?view=home&channel=hot'
      return
    }
    void notify({ type: 'return', epoch, route: view.value.route }).catch(fail)
  }
  function close() {
    savePosition()
    storePrefs()
    if (!bridge.window) {
      window.close()
      return
    }
    void bridge.window.close().catch(fail)
  }
  async function togglePin() {
    try {
      const next = !pinned.value
      await bridge.window?.setAlwaysOnTop(next)
      pinned.value = next
    } catch (err) {
      fail(err)
    }
  }
  onMounted(async () => {
    const root = document.documentElement
    root.addEventListener('pointerenter', wake)
    root.addEventListener('pointerleave', leave)
    document.addEventListener('scroll', onScroll, true)
    window.addEventListener('pagehide', savePosition)
    window.addEventListener('dragover', dragOver)
    window.addEventListener('drop', drop)
    try {
      if (import.meta.env.DEV && !nativeMini) {
        const { installMockBackend } = await import('../dev/mock-backend.ts')
        installMockBackend()
        loggedIn.value = true
        await load(view.value)
      } else {
        view.value.loading = true
        startup = window.setTimeout(() => {
          if (!epoch) {
            view.value.loading = false
            view.value.error = t('主窗口未响应，请重新打开迷你窗', 'Main window unavailable. Reopen the mini window.')
          }
        }, 8000)
        await bridge.start()
        pinned.value = await bridge.window!.isAlwaysOnTop()
      }
    } catch (err) {
      view.value.loading = false
      fail(err)
    }
  })
  onUnmounted(() => {
    bridge.stop()
    clearTimeout(startup)
    clearTimeout(hideTimer)
    clearTimeout(saveTimer)
    clearTimeout(prefTimer)
    document.documentElement.removeEventListener('pointerenter', wake)
    document.documentElement.removeEventListener('pointerleave', leave)
    document.removeEventListener('scroll', onScroll, true)
    window.removeEventListener('pagehide', savePosition)
    window.removeEventListener('dragover', dragOver)
    window.removeEventListener('drop', drop)
  })
  return reactive({
    ...toRefs(prefs),
    loggedIn,
    threadId,
    replyEnabled,
    draft,
    sending,
    replyNotice,
    submitReply,
    login: () => void notify({ type: 'login', epoch, tid: threadId.value }).catch(fail),
    pinned,
    hidden,
    docked,
    dockEdge,
    preview: !nativeMini,
    activeId,
    tabs: computed(() => tabs.value.map((item) => ({ id: item.id, title: topView(item).title }))),
    title: computed(() => view.value.title),
    kind: computed(() => view.value.route.kind),
    channel: computed(() => (view.value.route.kind === 'feed' ? view.value.route.channel : 'hot')),
    forum: computed(() => view.value.forum),
    items: computed(() => view.value.items),
    loading: computed(() => view.value.loading),
    error: computed(() => view.value.error),
    hasMore: computed(() => !!view.value.next),
    hasPrevious: computed(() => !!view.value.previous),
    canBack: computed(() => tab.value.index > 0),
    canForward: computed(() => tab.value.index + 1 < tab.value.stack.length),
    newTab: () => add(loggedIn.value ? { kind: 'feed', channel: 'recommended' } : home),
    select,
    closeTab,
    back: () => move(-1),
    forward: () => move(1),
    refresh: () => load(view.value, 'refresh'),
    more: () => load(view.value, 'more'),
    previous: () => load(view.value, 'previous'),
    feed: (channel: Channel) => go({ kind: 'feed', channel }),
    open: (item: MiniItem) => go({ kind: 'thread', tid: item.id, title: item.title }),
    openForum: (name: string) => go({ kind: 'forum', name }),
    toMain,
    togglePin,
    minimize: () => {
      savePosition()
      void bridge.window?.minimize().catch(fail)
    },
    close,
    wake
  })
}
