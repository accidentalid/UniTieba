<script setup lang="ts">
import { t } from '../../lib/i18n.ts'
import { ref, computed } from 'vue'
import Icon from '../ui/Icon.vue'
import TabItem from './TabItem.vue'
import { type DropOver, type Tab, ws, tabsIn, activateTab, closeTab, moveTab, newTab } from '../../stores/workspace.ts'
import { openCtx } from '../../stores/ui.ts'

const strip = ref<HTMLDivElement | null>(null)
const left = computed(() => tabsIn('left'))
const right = computed(() => tabsIn('right'))

/* ---------- pointer drag & drop ---------- */
let drag: { id: string; sx: number; sy: number; moved: boolean; offX: number; offY: number } | null = null
let ghost: HTMLDivElement | null = null
let suppressClick = false

function onPointerdown(e: PointerEvent, tab: Tab) {
  if (e.button !== 0) return
  if (e.target instanceof Element && e.target.closest('.tab-close')) return
  drag = { id: tab.id, sx: e.clientX, sy: e.clientY, moved: false, offX: 0, offY: 0 }
  try {
    if (e.currentTarget instanceof Element) e.currentTarget.setPointerCapture(e.pointerId)
  } catch {
    /* ignore */
  }
}

function makeGhost(e: PointerEvent) {
  if (!drag || !strip.value) return
  const src = strip.value.querySelector(`[data-tab-id="${drag.id}"]`)
  if (!src) return
  const r = src.getBoundingClientRect()
  ghost = document.createElement('div')
  ghost.className = 'tab tab-ghost'
  ghost.style.width = r.width + 'px'
  ghost.style.height = r.height + 'px'
  ghost.innerHTML = src.innerHTML
  document.body.appendChild(ghost)
  drag.offX = e.clientX - r.left
  drag.offY = e.clientY - r.top
}

function hitTest(x: number, y: number): DropOver | null {
  const el = document.elementFromPoint(x, y)
  if (!el) return null
  const tabEl = el.closest<HTMLElement>('[data-tab-id]')
  if (tabEl) {
    const tab = ws.tabs.find((o) => o.id === tabEl.dataset.tabId)
    if (!tab) return null
    const r = tabEl.getBoundingClientRect()
    const before = x < r.left + r.width / 2
    return { kind: 'strip', pane: tab.pane, index: tabsIn(tab.pane).indexOf(tab) + (before ? 0 : 1) }
  }
  const s = el.closest('.tabstrip')
  if (s) {
    const div = s.querySelector('.tab-divider')
    if (div && x > div.getBoundingClientRect().left)
      return { kind: 'strip', pane: 'right', index: tabsIn('right').length }
    return { kind: 'strip', pane: 'left', index: tabsIn('left').length }
  }
  const pane = el.closest<HTMLElement>('[data-pane-drop]')
  if (pane && (pane.dataset.paneDrop === 'left' || pane.dataset.paneDrop === 'right')) {
    const r = pane.getBoundingClientRect()
    return { kind: 'pane', pane: pane.dataset.paneDrop, half: x < r.left + r.width / 2 ? 'left' : 'right' }
  }
  return null
}

function onPointermove(e: PointerEvent) {
  if (!drag) return
  if (!drag.moved) {
    if (Math.hypot(e.clientX - drag.sx, e.clientY - drag.sy) < 6) return
    drag.moved = true
    ws.drag = { id: drag.id, over: null }
    makeGhost(e)
  }
  if (ghost) {
    ghost.style.transform = `translate(${e.clientX - drag.offX}px, ${e.clientY - drag.offY}px)`
  }
  if (ws.drag) ws.drag.over = hitTest(e.clientX, e.clientY)
}

function onPointerup(e: PointerEvent) {
  if (!drag) return
  const d = drag
  drag = null
  if (!d.moved) return
  suppressClick = true
  setTimeout(() => (suppressClick = false), 0)
  // the drop position is taken from the pointerup itself (a final move event is not guaranteed)
  const over = hitTest(e.clientX, e.clientY) || (ws.drag && ws.drag.over)
  if (ghost) {
    ghost.remove()
    ghost = null
  }
  ws.drag = null
  if (!over) return
  if (over.kind === 'strip') moveTab(d.id, over.pane, over.index)
  else moveTab(d.id, over.pane, over.half === 'left' ? 0 : -1, { activate: true })
}

function onSelect(tab: Tab) {
  if (suppressClick) return
  activateTab(tab.id)
}

function onCtx(e: MouseEvent, tab: Tab) {
  openCtx('tab', e, { id: tab.id })
}
</script>

<template>
  <!-- 标签栏右侧的空白区也是窗口拖拽区（与浏览器一致）；标签页本身是子元素，不受影响 -->
  <div
    ref="strip"
    class="tabstrip"
    data-tauri-drag-region
    @pointermove="onPointermove"
    @pointerup="onPointerup"
    @pointercancel="onPointerup"
  >
    <TransitionGroup name="tab" tag="div" class="tab-groups" data-tauri-drag-region>
      <template v-for="(tab, i) in left" :key="tab.id">
        <TabItem
          :tab="tab"
          :pos="i"
          :count="left.length"
          @select="onSelect"
          @close="closeTab(tab.id)"
          @ctx="onCtx"
          @pointerdown="onPointerdown"
        />
      </template>
      <div v-if="ws.split" key="__divider" class="tab-divider" />
      <template v-for="(tab, i) in right" :key="tab.id">
        <TabItem
          :tab="tab"
          :pos="i"
          :count="right.length"
          @select="onSelect"
          @close="closeTab(tab.id)"
          @ctx="onCtx"
          @pointerdown="onPointerdown"
        />
      </template>
    </TransitionGroup>
    <button
      class="icon-btn icon-btn-sm new-tab-btn"
      type="button"
      :title="t('新建标签页 (Ctrl+T)', 'New tab (Ctrl+T)')"
      @click="newTab()"
    >
      <Icon name="plus" :size="16" />
    </button>
  </div>
</template>
