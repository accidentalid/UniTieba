<script setup lang="ts">
import { ref, shallowRef, computed, watch, onMounted, onBeforeUnmount, type Component } from 'vue'
import Icon from '../ui/Icon.vue'
import {
  ws,
  tabsIn,
  activeTab,
  current,
  routeKey,
  saveScroll,
  loadScroll,
  focusPane,
  newTab,
  registerPaneScroller,
  type Pane,
  type Route
} from '../../stores/workspace.ts'
import { VIEWS } from '../../views/index.ts'

const props = defineProps<{ pane: Pane }>()
const scroller = ref<HTMLElement | null>(null)

const tab = computed(() => activeTab(props.pane))
const route = computed(() => current(tab.value))
const key = computed(() => (tab.value && route.value ? `${tab.value.id}:${routeKey(route.value)}` : ''))
const comp = computed(() => (route.value ? (VIEWS as Record<string, Component>)[route.value.view] || null : null))
const isFocused = computed(() => ws.focused === props.pane)
const dropHalf = computed(() =>
  ws.drag && ws.drag.over && ws.drag.over.kind === 'pane' && ws.drag.over.pane === props.pane ? ws.drag.over.half : ''
)

onMounted(() => registerPaneScroller(props.pane, scroller.value))
onBeforeUnmount(() => {
  registerPaneScroller(props.pane, null)
  cancelRestore()
  clearTimeout(expiryTimer)
})

// 每条路由有独立的 KeepAlive，移除键即可连同缓存的组件一起卸载。
// 仍开着的帖子标签保留阅读位置、附件和输入状态，其余后台页按最近访问顺序回收。
const IDLE_LIMIT = 6
const IDLE_MS = 10 * 60_000
interface CachedPage {
  key: string
  tabId: string
  route: Route
  expires: number
}
const pages = shallowRef<CachedPage[]>([])
let expiryTimer = 0

function updatePages() {
  clearTimeout(expiryTimer)
  const now = Date.now()
  const tabs = tabsIn(props.pane)
  const readers: CachedPage[] = []
  const idle: CachedPage[] = []
  for (const page of pages.value) {
    if (page.key === key.value) continue
    const owner = tabs.find((t) => t.id === page.tabId)
    if (!owner?.history.includes(page.route)) continue
    if (page.route.view === 'thread' && current(owner) === page.route) {
      readers.push(page)
      continue
    }
    if (!page.expires) page.expires = now + IDLE_MS
    if (page.expires > now) idle.push(page)
  }
  const recent = idle.slice(-IDLE_LIMIT)
  if (recent[0]) expiryTimer = window.setTimeout(updatePages, recent[0].expires - now)
  const next = [...readers, ...recent]
  if (tab.value && route.value) next.push({ key: key.value, tabId: tab.value.id, route: route.value, expires: 0 })
  pages.value = next
}

watch([key, () => tabsIn(props.pane).map(current)], updatePages, { immediate: true })

/* Scroll memory, per tab + route. The scroller element itself persists across
   routes, so its position has to be booked explicitly:
   1. before the pane re-renders, remember where the outgoing page was left;
   2. after render, put the incoming page back. The content may not have its
      final height yet (images, fonts), so keep re-applying until the position
      sticks; any user scroll intent cancels it. Timers are used on purpose —
      animation frames stop when the window is hidden or occluded. */
let shown: { id: string; route: Route } | null = null
let restoreToken = 0
let restoreTimer = 0
const SCROLL_KEYS = new Set(['ArrowUp', 'ArrowDown', 'PageUp', 'PageDown', 'Home', 'End', ' '])

watch(
  key,
  () => {
    if (shown && scroller.value) saveScroll(shown.id, shown.route, scroller.value.scrollTop)
    shown = key.value && tab.value && route.value ? { id: tab.value.id, route: route.value } : null
  },
  { flush: 'pre', immediate: true }
)

function cancelRestore() {
  restoreToken++
  clearTimeout(restoreTimer)
}
function onScrollKey(e: KeyboardEvent) {
  if (SCROLL_KEYS.has(e.key)) cancelRestore()
}

watch(
  key,
  () => {
    cancelRestore()
    if (!key.value || !scroller.value || !tab.value || !route.value) return
    const top = loadScroll(tab.value.id, route.value)
    const el = scroller.value
    const token = restoreToken
    el.scrollTop = top
    if (top <= 0) return
    const start = performance.now()
    let stable = 0
    const tick = () => {
      if (token !== restoreToken) return
      if (Math.abs(el.scrollTop - top) <= 1) stable++
      else {
        stable = 0
        el.scrollTop = top
      }
      if (stable >= 6 || performance.now() - start > 1200) return
      restoreTimer = window.setTimeout(tick, 40)
    }
    restoreTimer = window.setTimeout(tick, 40)
  },
  { flush: 'post' }
)
</script>

<template>
  <section
    class="pane"
    :class="{ 'is-focused': isFocused, 'is-drop-left': dropHalf === 'left', 'is-drop-right': dropHalf === 'right' }"
    :data-pane-drop="pane"
    @pointerdown.capture="focusPane(pane)"
    @focusin="focusPane(pane)"
  >
    <div
      ref="scroller"
      class="pane-scroll scroll"
      @wheel="cancelRestore"
      @pointerdown="cancelRestore"
      @touchstart="cancelRestore"
      @keydown="onScrollKey"
    >
      <KeepAlive v-for="page in pages" :key="page.key">
        <component
          :is="comp"
          v-if="page.key === key && comp && tab"
          :key="key"
          class="pane-view"
          :tab-id="tab.id"
          :route="route"
          :pane="pane"
          :reload="tab.reload"
        />
      </KeepAlive>
      <div v-if="!comp || !tab" class="empty-pane">
        <Icon name="tabsOverview" :size="36" style="color: var(--text-4)" />
        <span>把标签页拖到这里，或者新建一个</span>
        <button class="btn btn-sm" type="button" @click="newTab(pane)">新建标签页</button>
      </div>
    </div>
  </section>
</template>
