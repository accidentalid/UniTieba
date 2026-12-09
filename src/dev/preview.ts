/* Dev-only deep-link params, e.g.
   ?view=thread&id=t-edg&split=1&theme=dark&shell=flat&width=compact&side=t-csgo-butterfly&login=1&ipc=1
   Loaded only under import.meta.env.DEV for browser debugging and screenshots. */
import { createApp } from 'vue'
import { isTauri } from '@tauri-apps/api/core'
import {
  ACCENT_PRESETS,
  settings,
  type AccentId,
  type FeedStyle,
  type FontSize,
  type ReadingWidth,
  type ShellStyle,
  type ThemeMode
} from '../stores/settings.ts'
import { ui } from '../stores/ui'
import { ws, navigate, enableSplit, createTab, type ViewName } from '../stores/workspace.ts'
import IpcProbe from './IpcProbe.vue'
import { installMockBackend } from './mock-backend'

// 不在 Tauri 里（浏览器联调 / 截图脚本）时装上假后端，让真实的 commands 绑定照常工作
if (!isTauri()) installMockBackend()

let probeApp: ReturnType<typeof createApp> | null = null

/** 挂载 IPC 探针浮层（独立 Vue 实例，不占用应用的弹层状态）。 */
function openIpcProbe(): void {
  if (probeApp) return
  const host = document.createElement('div')
  host.id = 'dev-ipc-probe'
  document.body.appendChild(host)
  probeApp = createApp(IpcProbe, { onClose: closeIpcProbe })
  probeApp.mount(host)
}

function closeIpcProbe(): void {
  probeApp?.unmount()
  probeApp = null
  document.getElementById('dev-ipc-probe')?.remove()
}

export function applyPreviewParams(): void {
  if (typeof location === 'undefined') return
  const p = new URLSearchParams(location.search)
  const getNonEmpty = (k: string): string | null => {
    const v = p.get(k)
    return v !== null && v !== '' ? v : null
  }

  // ?ipc=1 打开 IPC 探针浮层：用类型化绑定真实调用 get_threads
  if (p.get('ipc') === '1') openIpcProbe()

  const pick = <T extends string>(key: string, valid: readonly T[]): T | null => {
    const value = getNonEmpty(key)
    return value && (valid as readonly string[]).includes(value) ? (value as T) : null
  }
  const theme = pick<ThemeMode>('theme', ['light', 'dark', 'system'])
  if (theme) settings.theme = theme
  const shell = pick<ShellStyle>('shell', ['layered', 'flat'])
  if (shell) settings.shell = shell
  const width = pick<ReadingWidth>('width', ['compact', 'medium', 'wide'])
  if (width) settings.readingWidth = width
  const font = pick<FontSize>('font', ['small', 'medium', 'large'])
  if (font) settings.fontSize = font
  const feed = pick<FeedStyle>('feed', ['card', 'divider'])
  if (feed) settings.feedStyle = feed
  const accent = pick<AccentId>(
    'accent',
    ACCENT_PRESETS.map((preset) => preset.id)
  )
  if (accent) settings.accentPreset = accent

  // ?login=1 直接弹出登录框
  if (p.get('login') === '1') ui.modal = { type: 'login' }

  // 深链接里的 id 都是数字（tid / fid）
  const id = (key: string): number | undefined => {
    const value = Number(p.get(key))
    return Number.isInteger(value) && value > 0 ? value : undefined
  }
  const view = p.get('view')
  const home = ws.tabs[0]
  if (view === 'bar') navigate({ view: 'bar', forumId: id('forum') ?? 0 }, { replace: true })
  else if (view === 'thread')
    navigate({ view: 'thread', threadId: id('id') ?? 0, floor: Number(p.get('floor')) || undefined }, { replace: true })
  else if (view === 'search') navigate({ view: 'search', q: p.get('q') || '', cat: 'all' }, { replace: true })
  else if (view === 'home') navigate({ view: 'home', channel: p.get('channel') || 'recommended' }, { replace: true })
  else if (view === 'settings')
    navigate({ view: 'settings', section: p.get('section') || undefined }, { replace: true })
  else if (view && view !== 'newtab') navigate({ view: view as ViewName }, { replace: true })
  else if (view === 'newtab' && home) {
    ws.tabs.splice(0, 1)
    createTab('left', { view: 'newtab' }, { activate: true })
    ws.tabs.unshift(home)
    home.active = false
  }

  const side = p.get('side')
  if (side || p.get('split') === '1') {
    enableSplit()
    if (side) createTab('right', { view: 'thread', threadId: Number(side) || 0 }, { activate: true, focus: false })
  }
}
