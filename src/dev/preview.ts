/* Dev-only deep-link params, e.g.
   ?view=thread&id=t-edg&split=1&theme=dark&shell=flat&width=compact&side=t-csgo-butterfly&login=1
   Loaded only under import.meta.env.DEV for browser debugging and screenshots. */
import { settings } from '../stores/settings.js'
import { ui } from '../stores/ui'
import { ws, navigate, enableSplit, createTab } from '../stores/workspace.js'

export function applyPreviewParams(): void {
  if (typeof location === 'undefined') return
  const p = new URLSearchParams(location.search)
  const getNonEmpty = (k: string): string | null => {
    const v = p.get(k)
    return v !== null && v !== '' ? v : null
  }

  const theme = getNonEmpty('theme')
  if (theme) settings.theme = theme
  const shell = getNonEmpty('shell')
  if (shell) settings.shell = shell
  const width = getNonEmpty('width')
  if (width) settings.readingWidth = width
  const font = getNonEmpty('font')
  if (font) settings.fontSize = font
  const feed = getNonEmpty('feed')
  if (feed) settings.feedStyle = feed
  const accent = getNonEmpty('accent')
  if (accent) settings.accentPreset = accent

  // ?login=1 直接弹出登录框；?logout=1 模拟已退出登录（标题栏显示「登录」）
  if (p.get('login') === '1') ui.modal = { type: 'login' }
  if (p.get('logout') === '1') ui.loggedOut = true

  const view = p.get('view')
  const home = ws.tabs[0]
  if (view === 'bar') navigate({ view: 'bar', forumId: p.get('forum') || 'csgo' }, { replace: true })
  else if (view === 'thread')
    navigate(
      { view: 'thread', threadId: p.get('id') || 't-edg', floor: Number(p.get('floor')) || undefined },
      { replace: true }
    )
  else if (view === 'search') navigate({ view: 'search', q: p.get('q') || '康康', cat: 'all' }, { replace: true })
  else if (view === 'home') navigate({ view: 'home', channel: p.get('channel') || 'following' }, { replace: true })
  else if (view && view !== 'newtab') navigate({ view }, { replace: true })
  else if (view === 'newtab' && home) {
    ws.tabs.splice(0, 1)
    createTab('left', { view: 'newtab' }, { activate: true })
    ws.tabs.unshift(home)
    home.active = false
  }

  const side = p.get('side')
  if (side || p.get('split') === '1') {
    enableSplit()
    if (side) createTab('right', { view: 'thread', threadId: side }, { activate: true, focus: false })
  }
}
