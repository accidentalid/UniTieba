import { watch } from 'vue'
import { isTauri } from '@tauri-apps/api/core'
import { emitTo, listen } from '@tauri-apps/api/event'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { commands } from '../bindings.ts'
import { call, errorMessage } from '../lib/api.ts'
import { isDark, settings } from '../stores/settings.ts'
import { session } from '../stores/session.ts'
import { openModal, toast, ui } from '../stores/ui.ts'
import { activeRoute, createTab, current, navigate, ws, type Pane, type Route } from '../stores/workspace.ts'
import {
  forumOf,
  history,
  recordHistory,
  recordingOwner,
  rememberForum,
  rememberThread,
  saveReadingProgress,
  threadTitle,
  touchForum
} from '../stores/library.ts'
import { fetchMiniPage } from './data.ts'
import { installMiniReplies } from './replies.ts'
import {
  defaultPreferences,
  TO_CHILD,
  TO_MAIN,
  type ChildMessage,
  type HostMessage,
  type MiniContext,
  type MiniRoute,
  type Preferences
} from './model.ts'

export const miniSupported = isTauri() && /Windows NT/i.test(navigator.userAgent)
const PREFS_KEY = 'unitieba.mini.appearance.v1'
function readPreferences(): Preferences {
  try {
    const p = JSON.parse(localStorage.getItem(PREFS_KEY) ?? 'null')
    if (
      p &&
      Number.isFinite(p.background) &&
      p.background >= 0 &&
      p.background <= 100 &&
      Number.isFinite(p.opacity) &&
      p.opacity >= 15 &&
      p.opacity <= 100 &&
      typeof p.stealth === 'boolean'
    )
      return p
  } catch {
    /* 受限存储使用默认值 */
  }
  return { ...defaultPreferences }
}
let prefs = readPreferences()
let epoch = 1
let lastProgress = 0
let serial = 0
let launch: MiniContext['open']
let connected = false

export function canUseMini(route: Route | null) {
  if (!miniSupported) return false
  if (route?.view === 'thread') return !!route.threadId
  if (route?.view === 'bar') return !!(route.forumName || forumOf(route.forumId ?? 0)?.name)
  return route?.view === 'home'
}

export function routeForMini(route: Route | null, pane: Pane = ws.focused): MiniRoute | null {
  if (route?.view === 'thread' && route.threadId) {
    const visible =
      activeRoute(pane) === route
        ? Number(
            document.querySelector<HTMLElement>('[data-pane-drop="' + pane + '"] [data-reading-post]')?.dataset
              .readingPost
          )
        : 0
    const mark = !settings.incognito ? history.value.find((item) => item.tid === route.threadId)?.postId : undefined
    return {
      kind: 'thread',
      tid: route.threadId,
      title: threadTitle(route.threadId),
      postId: visible || route.postId || mark
    }
  }
  if (route?.view === 'bar') {
    const name = route.forumName || forumOf(route.forumId ?? 0)?.name
    if (name) return { kind: 'forum', name }
  }
  if (route?.view !== 'home') return null
  return { kind: 'feed', channel: homeChannel(route) }
}

function homeChannel(route: Route) {
  if (!session.user || route.channel === 'hot') return 'hot'
  return route.channel === 'following' ? 'following' : 'recommended'
}

function send(message: HostMessage) {
  return emitTo('mini', TO_CHILD, message).catch(() => {
    connected = false
  })
}
function sendContext(open?: MiniContext['open']) {
  const style = document.documentElement.style
  return send({
    type: 'context',
    context: {
      epoch,
      loggedIn: !!session.user,
      replyEnabled: settings.labPosting,
      dark: isDark(),
      accent: style.getPropertyValue('--accent-rgb'),
      foreground: style.getPropertyValue('--on-accent'),
      tint: style.getPropertyValue('--accent-tint'),
      prefs,
      open
    }
  })
}
export async function openMini(route: MiniRoute | null = routeForMini(activeRoute(ws.focused))) {
  if (!miniSupported || !route) return
  launch = { id: ++serial, route }
  try {
    await call(commands.openMiniWindow())
    // 新窗口要等子窗安装监听器；已存在的窗口直接打开新内容。
    if (connected) await sendContext(launch)
  } catch (err) {
    toast(errorMessage(err), { icon: 'info' })
  }
}

function restoreToMain(route: MiniRoute) {
  let target: Route
  if (route.kind === 'thread') target = { view: 'thread', threadId: route.tid, postId: route.postId }
  else if (route.kind === 'forum') target = { view: 'bar', forumName: route.name }
  else target = { view: 'home', channel: route.channel }
  const existing = ws.tabs.find((tab) => {
    const r = current(tab)
    if (!r || r.view !== target.view) return false
    if (route.kind === 'thread') return r.threadId === route.tid
    if (route.kind === 'forum') return (r.forumName || forumOf(r.forumId ?? 0)?.name) === route.name
    return homeChannel(r) === route.channel
  })
  if (existing) navigate(target, { tabId: existing.id, replace: true })
  else createTab(ws.focused, target)
}

async function focusMain() {
  const main = getCurrentWindow()
  await main.show()
  await main.unminimize()
  await main.setFocus()
}

let loginThread = 0
async function receive(msg: ChildMessage, replies: ReturnType<typeof installMiniReplies>) {
  if (msg.type === 'ready') {
    connected = true
    lastProgress = 0
    await sendContext(launch)
    return
  }
  if (msg.epoch !== epoch) return
  if (msg.type === 'login') {
    if (settings.labPosting && !session.user && !ui.modal) {
      loginThread = msg.tid
      openModal('login')
    }
    return focusMain()
  }
  if (msg.type === 'select-thread' || msg.type === 'draft' || msg.type === 'reply') return replies.receive(msg)
  if (msg.type === 'prefs') {
    prefs = msg.prefs
    try {
      localStorage.setItem(PREFS_KEY, JSON.stringify(prefs))
    } catch {
      /* 本次仍有效 */
    }
    return
  }
  if (msg.type === 'progress') {
    if (msg.seq <= lastProgress) return
    lastProgress = msg.seq
    saveReadingProgress(msg.tid, msg.postId, msg.floor, recordingOwner.value)
    return
  }
  if (msg.type === 'return') {
    restoreToMain(msg.route)
    return focusMain()
  }
  if (msg.type !== 'load') return
  const { epoch: requestEpoch, id, request } = msg
  const owner = recordingOwner.value
  try {
    const page = await fetchMiniPage(request)
    if (epoch !== requestEpoch) return
    const route = request.route
    if (!request.cursor && page.forumId) {
      const forum = { id: page.forumId, name: page.forum, avatar: '' }
      if (route.kind === 'forum') touchForum(forum, owner)
      if (route.kind === 'thread') {
        rememberThread(route.tid, page.title, forum.id)
        rememberForum(forum)
        if (!request.refresh) recordHistory(route.tid, page.title, forum, owner)
      }
    }
    await send({ type: 'result', epoch, id, data: page })
  } catch (err) {
    if (epoch === requestEpoch) await send({ type: 'result', epoch, id, error: errorMessage(err) })
  }
}

export function installMiniHost() {
  if (!miniSupported) return
  let stopped = false
  const replies = installMiniReplies(() => epoch, send, focusMain)
  const stopLogin = watch(
    () => ui.modal?.type,
    (type) => {
      if (type !== 'login') loginThread = 0
    }
  )
  const registered = listen<ChildMessage>(
    TO_MAIN,
    (event) => {
      if (!stopped) void receive(event.payload, replies).catch((err) => toast(errorMessage(err), { icon: 'info' }))
    },
    { target: 'main' }
  )
  const reset = watch(
    [() => session.epoch, () => settings.incognito, () => JSON.stringify(settings.blockKeywords)],
    ([account], [previous]) => {
      epoch++
      lastProgress = 0
      replies.reset()
      launch =
        account !== previous && session.user && loginThread
          ? { id: ++serial, route: { kind: 'thread', tid: loginThread } }
          : undefined
      loginThread = 0
      if (connected) void sendContext(launch)
    },
    { flush: 'sync' }
  )
  const theme = watch(
    [isDark, () => settings.accentPreset, () => settings.labPosting],
    () => {
      if (connected) void sendContext()
    },
    { flush: 'post' }
  )
  return () => {
    stopped = true
    connected = false
    launch = undefined
    loginThread = 0
    stopLogin()
    replies.stop()
    reset()
    theme()
    void registered.then((stop) => stop())
  }
}
