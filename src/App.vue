<script setup lang="ts">
import { ref, watch, onMounted, onBeforeUnmount } from 'vue'
import TitleBar from './components/shell/TitleBar.vue'
import NavRail from './components/shell/NavRail.vue'
import WorkStage from './components/shell/WorkStage.vue'
import ContextMenuHost from './components/overlays/ContextMenuHost.vue'
import ModalHost from './components/overlays/ModalHost.vue'
import ToastHost from './components/overlays/ToastHost.vue'
import LoadingPill from './components/overlays/LoadingPill.vue'
import HoverPreview from './components/overlays/HoverPreview.vue'
import {
  ws,
  focusedTab,
  activeRoute,
  routeKey,
  back,
  forward,
  closeTab,
  newTab,
  reload,
  toggleSplit,
  activateTab,
  tabsIn,
  type Pane,
  type ViewName
} from './stores/workspace.ts'
import { ui, dismissTop, openModal, openCtx, closeCtx, closePopover, focusSearch, type CtxKind } from './stores/ui'
import { navOpen, toggleNav } from './stores/settings.ts'
import { startUpdateChecks } from './stores/updates.ts'
import { installMiniHost } from './mini/host.ts'
import SearchPopover from './components/overlays/SearchPopover.vue'
import { syncDiagnosticPage } from './lib/diagnostics'
import { isImeKey } from './lib/keyboard.ts'

const frame = ref<HTMLElement | null>(null)
let frameObserver: ResizeObserver | null = null
let stopUpdateChecks: (() => void) | undefined

watch(
  () => {
    const r = activeRoute(ws.focused)
    return r ? `${routeKey(r)}@${ws.focused}` : ''
  },
  () => {
    if (ui.popover === 'search') closePopover()
    const r = activeRoute(ws.focused)
    const desc = r
      ? [r.view, r.forumName || r.forumId, r.threadId, r.userId, r.channel, r.tab, r.section]
          .filter((v) => v !== undefined && v !== '')
          .join(':')
      : '-'
    syncDiagnosticPage(desc)
  },
  { immediate: true }
)

function onKey(e: KeyboardEvent) {
  if (isImeKey(e)) return
  const el = e.target as HTMLElement | null
  const inInput = !!el && (/^(INPUT|TEXTAREA|SELECT)$/.test(el.tagName) || el.isContentEditable)
  if (e.key === 'Escape') {
    if (dismissTop()) e.preventDefault()
    return
  }
  if (ui.modal) return
  if (e.altKey && e.key === 'ArrowLeft') {
    e.preventDefault()
    back()
    return
  }
  if (e.altKey && e.key === 'ArrowRight') {
    e.preventDefault()
    forward()
    return
  }
  if (e.key === '?' && !inInput && !e.ctrlKey && !e.metaKey && !e.altKey) {
    openModal('hotkeys')
    return
  }
  if (!(e.ctrlKey || e.metaKey)) return
  const k = e.key.toLowerCase()
  if (k === 'k' || k === 'e' || k === 'l') {
    e.preventDefault()
    focusSearch()
  } else if (k === 't') {
    e.preventDefault()
    newTab()
  } else if (k === 'w') {
    e.preventDefault()
    const t = focusedTab.value
    if (t) closeTab(t.id)
  } else if (k === 'r') {
    e.preventDefault()
    reload()
  } else if (k === 'b') {
    e.preventDefault()
    toggleNav()
  } else if (k === '\\') {
    e.preventDefault()
    toggleSplit()
  } else if (k === 'tab') {
    e.preventDefault()
    const list = tabsIn(ws.focused)
    if (list.length > 1) {
      const i = list.findIndex((t) => t.active)
      const next = list[(i + (e.shiftKey ? -1 : 1) + list.length) % list.length]
      if (next) activateTab(next.id)
    }
  } else if (k >= '1' && k <= '9') {
    e.preventDefault()
    const list = tabsIn(ws.focused)
    const t = k === '9' ? list[list.length - 1] : list[Number(k) - 1]
    if (t) activateTab(t.id)
  }
}

function onPointerDown(e: PointerEvent) {
  const target = e.target as Element | null
  if (ui.ctx && !target?.closest('.ctx-menu')) closeCtx()
  if (ui.popover && !target?.closest('[data-popover-root]')) closePopover()
}

const PAGE_MENU_VIEWS = new Set<ViewName>(['home', 'forums', 'bar', 'search', 'reading', 'profile'])

function extractReadingBlockText(target: Element | null): string {
  const rich = target?.closest<HTMLElement>('.fl-text, .sr-text, .th-title')
  if (rich?.textContent?.trim()) return rich.textContent.trim()
  const floor = target?.closest<HTMLElement>('.floor')?.querySelector<HTMLElement>('.fl-text')
  return floor?.textContent?.trim() ?? ''
}

function onCtxMenu(e: MouseEvent) {
  const target = e.target as Element | null
  // 可编辑框保留浏览器原生文本菜单（复制/粘贴/剪切/全选）
  if (target?.closest('input, textarea, [contenteditable="true"], [contenteditable=""]')) return
  // 其他区域一律屏蔽 WebView2 默认浏览器菜单
  e.preventDefault()

  const selected = window.getSelection()?.toString().trim() ?? ''

  // 网格在 MediaGrid 中保留分组与楼层信息。大图从当前图片取原图地址。
  const img = target?.closest<HTMLImageElement>('img[data-full-src]')
  if (img?.dataset.fullSrc) {
    openCtx('image', e, {
      src: img.dataset.fullSrc,
      inLightbox: Boolean(img.closest('.lb')),
      selected: selected || undefined
    })
    return
  }

  const el = target?.closest<HTMLElement>('[data-ctx]')
  if (el?.dataset.ctx) {
    // data-ctx-from tells the menu where the item was invoked (e.g. the nav rail adds "从侧栏移除")
    openCtx(el.dataset.ctx as CtxKind, e, {
      id: el.dataset.id,
      title: el.dataset.title || undefined,
      from: el.dataset.ctxFrom || undefined,
      selected: selected || undefined
    })
    return
  }

  const paneEl = target?.closest<HTMLElement>('[data-pane-drop]')
  if (paneEl) {
    const pane = (paneEl.dataset.paneDrop === 'right' ? 'right' : 'left') as Pane
    const route = activeRoute(pane)
    const view = route?.view
    if (view === 'thread') {
      const blockText = selected ? '' : extractReadingBlockText(target)
      openCtx('threadPage', e, {
        pane,
        threadId: route?.threadId,
        selected: selected || undefined,
        blockText: blockText || undefined
      })
      return
    }
    if (view && PAGE_MENU_VIEWS.has(view)) {
      openCtx('page', e, { pane, selected: selected || undefined })
      return
    }
  }

  if (selected) {
    openCtx('selection', e, { selected })
    return
  }
  closeCtx()
}

let stopMiniHost: (() => void) | undefined
onMounted(() => {
  stopMiniHost = installMiniHost()
  // App 只在用户同意首次使用声明后挂载。检查在后台进行，不阻塞首页。
  stopUpdateChecks = startUpdateChecks()
  window.addEventListener('keydown', onKey)
  window.addEventListener('pointerdown', onPointerDown, true)
  window.addEventListener('contextmenu', onCtxMenu)
  // live width of the app frame → drives the nav-rail expand/collapse breakpoint
  frameObserver = new ResizeObserver(([entry]) => {
    if (entry) ui.appWidth = Math.round(entry.contentRect.width)
  })
  if (frame.value) frameObserver.observe(frame.value)
})
onBeforeUnmount(() => {
  stopUpdateChecks?.()
  stopMiniHost?.()
  frameObserver?.disconnect()
  window.removeEventListener('keydown', onKey)
  window.removeEventListener('pointerdown', onPointerDown, true)
  window.removeEventListener('contextmenu', onCtxMenu)
})
</script>

<template>
  <div ref="frame" class="app" :class="{ 'is-nav-open': navOpen }">
    <TitleBar />
    <NavRail />
    <WorkStage :inert="!!ui.modal" />
    <SearchPopover v-if="ui.popover === 'search'" />
    <ContextMenuHost />
    <ModalHost />
    <ToastHost />
    <LoadingPill />
    <HoverPreview />
  </div>
</template>
