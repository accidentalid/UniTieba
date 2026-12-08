<script setup lang="ts">
import { ref, onMounted, onBeforeUnmount } from 'vue'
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
  back,
  forward,
  closeTab,
  newTab,
  reload,
  toggleSplit,
  activateTab,
  tabsIn
} from './stores/workspace.ts'
import { ui, closeOverlays, openModal, openCtx, closeCtx, closePopover, focusSearch, type CtxKind } from './stores/ui'
import { navOpen, toggleNav } from './stores/settings.ts'
import { refreshUser } from './stores/session'

const frame = ref<HTMLElement | null>(null)
let frameObserver: ResizeObserver | null = null

onMounted(() => {
  // 启动时向后端确认当前账号（登录态相关的列表会跟着 session 变化自动加载）
  void refreshUser()
})

function onKey(e: KeyboardEvent) {
  const el = e.target as HTMLElement | null
  const inInput = !!el && (/^(INPUT|TEXTAREA|SELECT)$/.test(el.tagName) || el.isContentEditable)
  if (e.key === 'Escape') {
    if (closeOverlays()) e.preventDefault()
    return
  }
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

function onCtxMenu(e: MouseEvent) {
  const target = e.target as Element | null
  const el = target?.closest<HTMLElement>('[data-ctx]')
  if (!el || !el.dataset.ctx) return
  // data-ctx-from tells the menu where the item was invoked (e.g. the nav rail adds "从侧栏移除")
  // data-ctx 只由本仓模板写成 'forum' / 'thread'（'tab' 走 openCtx 直调），这里收窄为联合类型
  openCtx(el.dataset.ctx as CtxKind, e, {
    id: el.dataset.id,
    title: el.dataset.title || undefined,
    from: el.dataset.ctxFrom || undefined
  })
}

onMounted(() => {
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
    <WorkStage />
    <ContextMenuHost />
    <ModalHost />
    <ToastHost />
    <LoadingPill />
    <HoverPreview />
  </div>
</template>
