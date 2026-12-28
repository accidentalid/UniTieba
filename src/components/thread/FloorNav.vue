<script setup lang="ts">
import { t } from '../../lib/i18n.ts'
import { ref, computed, watch, nextTick, type PropType } from 'vue'
import Icon from '../ui/Icon.vue'
import { forumLabel } from '../../lib/format.ts'
import type { FloorNavForum, FloorNavItem } from '../../lib/models'

/* Neotieba-style floor navigator, pinned to the right edge of the pane.
   · idle: a column of hairline dashes, one per floor, laid out like a minimap
     of the whole thread; the floor in view is darker and longer.
   · hover: a pop-out panel listing the floors around the cursor
     (avatar · N 楼 · excerpt). The current floor is emphasised, the row under
     the pointer is highlighted, clicking a row jumps to that floor. */

interface Geo {
  tops: Record<string, number>
  contentH: number
  viewH: number
}

const props = defineProps({
  items: { type: Array as PropType<FloorNavItem[]>, default: () => [] },
  geo: { type: Object as PropType<Geo>, default: () => ({ tops: {}, contentH: 0, viewH: 0 }) }, // measured by the thread view
  current: { type: String, default: '' }, // key of the floor currently in view
  forum: { type: Object as PropType<FloorNavForum | null>, default: null },
  total: { type: Number, default: 0 }, // replies the thread claims to have → page indicator
  pageSize: { type: Number, default: 30 } // same page size the thread view fetches with
})
const emit = defineEmits<{ jump: [item: FloorNavItem]; top: [] }>()
const opOnly = defineModel<boolean>('opOnly')
const reverse = defineModel<boolean>('reverse')
const noImg = defineModel<boolean>('noImg')

/* geometry, in px */
const TOP = 64 // keep clear of the sticky tool bar
const BOTTOM = 24
const MIN_GAP = 7 // dashes thinner than this get dropped (the current floor is always kept)
const WIN = 10 // rows in the pop-out list
const ROW = 30

const rulerH = computed(() => Math.max(0, (props.geo.viewH || 0) - TOP - BOTTOM))
const yOf = (key: string): number => TOP + ((props.geo.tops[key] || 0) / Math.max(1, props.geo.contentH)) * rulerH.value

const dashes = computed(() => {
  const list = props.items
  const step = Math.max(1, Math.ceil((list.length * MIN_GAP) / Math.max(1, rulerH.value)))
  return list.filter((it, i) => i % step === 0 || it.key === props.current)
})

/* ---------- pop-out panel ---------- */
const open = ref(false)
const hoverKey = ref('')
const cursorY = ref(0)
const panelEl = ref<HTMLElement | null>(null)
const panelH = ref(0)
let closeTimer: ReturnType<typeof setTimeout> | undefined

const hoverIdx = computed(() =>
  Math.max(
    0,
    props.items.findIndex((it) => it.key === hoverKey.value)
  )
)
const start = computed(() => Math.min(Math.max(0, hoverIdx.value - 4), Math.max(0, props.items.length - WIN)))
const rows = computed(() => props.items.slice(start.value, start.value + WIN))

/* keep the hovered row under the pointer, clamped to the visible area */
const panelTop = computed(() => {
  const viewH = props.geo.viewH || 600
  const h = panelH.value || rows.value.length * ROW + 44
  const maxTop = Math.max(TOP, viewH - h - BOTTOM)
  return Math.round(Math.min(Math.max(TOP, cursorY.value - (hoverIdx.value - start.value) * ROW - 6), maxTop))
})

watch([open, rows], () => {
  nextTick(() => {
    panelH.value = panelEl.value ? panelEl.value.offsetHeight : 0
  })
})

function keyAtY(y: number): string {
  const target = ((y - TOP) / Math.max(1, rulerH.value)) * props.geo.contentH
  let best: FloorNavItem | undefined
  let bestD = Infinity
  for (const it of props.items) {
    const d = Math.abs((props.geo.tops[it.key] || 0) - target)
    if (d < bestD) {
      bestD = d
      best = it
    }
  }
  return best?.key ?? ''
}

function onOver(): void {
  clearTimeout(closeTimer)
  if (!open.value) {
    open.value = true
    if (!hoverKey.value) {
      hoverKey.value = props.current || (props.items[0] ? props.items[0].key : '')
      cursorY.value = yOf(hoverKey.value)
    }
  }
}
function onOut(e: MouseEvent): void {
  // only leave when the pointer actually exits the navigator (ruler + panel)
  const current = e.currentTarget as HTMLElement | null
  if (e.relatedTarget instanceof Node && current?.contains(e.relatedTarget)) return
  clearTimeout(closeTimer)
  closeTimer = setTimeout(() => {
    open.value = false
  }, 140)
}
function onMove(e: MouseEvent): void {
  // only the ruler drives the position; inside the panel the rows highlight themselves
  const target = e.target as Element | null
  if (!target?.closest('.fnav-zone')) return
  const y = e.clientY - (e.currentTarget as HTMLElement).getBoundingClientRect().top
  cursorY.value = y
  const k = keyAtY(y)
  if (k) hoverKey.value = k
}

const curItem = computed(() => props.items.find((it) => it.key === props.current) ?? null)
const curLabel = computed(() =>
  curItem.value
    ? curItem.value.mine
      ? t('新楼', 'New')
      : t(`${curItem.value.floor} 楼`, `#${curItem.value.floor}`)
    : '—'
)
const pages = computed(() => Math.max(1, Math.ceil(props.total / props.pageSize)))
const page = computed(() =>
  Math.min(pages.value, Math.max(1, Math.ceil((curItem.value ? curItem.value.floor : 1) / props.pageSize)))
)
const excerpt = (text: string): string =>
  String(text || '')
    .replace(/\s+/g, ' ')
    .trim()
</script>

<template>
  <div class="fnav-anchor" @mouseover="onOver" @mouseout="onOut" @mousemove="onMove">
    <div class="fnav-zone" :style="{ height: geo.viewH ? geo.viewH - 56 + 'px' : '100vh' }">
      <span
        v-for="it in dashes"
        :key="it.key"
        class="fnav-dash"
        :class="{ 'is-cur': it.key === current, 'is-hover': open && it.key === hoverKey }"
        :style="{ top: yOf(it.key) - 56 + 'px' }"
      />
    </div>

    <Transition name="pop">
      <div v-if="open" ref="panelEl" class="fnav-panel" :style="{ top: panelTop + 'px' }">
        <button
          v-for="it in rows"
          :key="it.key"
          class="fnav-row"
          :class="{ 'is-cur': it.key === current, 'is-op': it.isOp }"
          type="button"
          :title="excerpt(it.text)"
          @click="emit('jump', it)"
        >
          <img class="avatar" :src="it.avatar" alt="" />
          <span class="fnav-no num">{{ it.mine ? t('新 楼', 'New') : t(`${it.floor} 楼`, `#${it.floor}`) }}</span>
          <span class="fnav-ex">{{ excerpt(it.text) }}</span>
          <span class="fnav-dash" :class="{ 'is-cur': it.key === current }" />
        </button>

        <div class="fnav-foot">
          <span class="fnav-page num">{{ curLabel }} · {{ t(`${page}/${pages} 页`, `Page ${page}/${pages}`) }}</span>
          <span class="spacer" />
          <button
            class="icon-btn icon-btn-sm"
            :class="{ 'is-active': opOnly }"
            type="button"
            :title="t('只看楼主', 'Only show posts by the OP')"
            @click="opOnly = !opOnly"
          >
            <Icon name="user" :size="16" />
          </button>
          <button
            class="icon-btn icon-btn-sm"
            :class="{ 'is-active': reverse }"
            type="button"
            :title="reverse ? t('切换为正序', 'Oldest first') : t('切换为倒序', 'Newest first')"
            @click="reverse = !reverse"
          >
            <Icon :name="reverse ? 'sortUp' : 'sortDown'" :size="16" />
          </button>
          <button
            class="icon-btn icon-btn-sm"
            :class="{ 'is-active': noImg }"
            type="button"
            :title="t('无图模式', 'Hide images')"
            @click="noImg = !noImg"
          >
            <Icon name="imageOff" :size="16" />
          </button>
          <button class="icon-btn icon-btn-sm" type="button" :title="t('回到顶部', 'Back to top')" @click="emit('top')">
            <Icon name="arrowUp" :size="16" />
          </button>
        </div>

        <div v-if="forum" class="fnav-me">
          <img v-if="forum.avatar" class="avatar" :src="forum.avatar" alt="" />
          <span class="fnav-forum">{{ forumLabel(forum.name) }}</span>
          <span v-if="forum.level !== null" class="num">Lv{{ forum.level }}</span>
        </div>
      </div>
    </Transition>
  </div>
</template>

<style scoped>
/* zero-height sticky anchor at the top of the thread: its children stay pinned
   to the pane while the content scrolls, without leaving the scrolled subtree
   (so tabs, split panes and KeepAlive keep working unchanged) */
.fnav-anchor {
  position: sticky;
  top: 0;
  height: 0;
  z-index: 6;
  margin: 0 calc(-1 * var(--pane-pad));
  pointer-events: none;
}
.fnav-zone {
  position: absolute;
  right: 0;
  top: 56px;
  width: 44px;
  pointer-events: auto;
  cursor: pointer;
}
.fnav-dash {
  position: absolute;
  right: 24px;
  width: 14px;
  height: 2px;
  margin-top: -1px;
  border-radius: 1px;
  background: var(--text-4);
  transition:
    width var(--dur-1),
    background var(--dur-1);
}
.fnav-dash.is-hover {
  width: 18px;
  background: var(--text-2);
}
.fnav-dash.is-cur {
  width: 22px;
  height: 3px;
  margin-top: -1.5px;
  background: var(--text-1);
}

/* 浮窗 */
.fnav-panel {
  position: absolute;
  right: 48px;
  width: 300px;
  padding: 4px;
  border-radius: var(--radius-md);
  background: var(--bg-surface);
  box-shadow: var(--shadow-pop);
  pointer-events: auto;
  transform-origin: right top;
}
.fnav-row {
  display: flex;
  align-items: center;
  gap: 8px;
  width: 100%;
  height: 30px;
  padding: 0 8px;
  border-radius: var(--radius-sm);
  text-align: left;
  font-size: var(--fs-xs);
  color: var(--text-2);
}
.fnav-row:hover {
  background: var(--bg-subtle);
}
.fnav-row .avatar {
  width: 18px;
  height: 18px;
  border-radius: 50%;
  flex-shrink: 0;
}
.fnav-no {
  width: 34px;
  flex-shrink: 0;
  color: var(--text-3);
}
.fnav-row.is-op .fnav-no {
  color: var(--accent);
}
.fnav-ex {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.fnav-row.is-cur {
  color: var(--text-1);
  font-weight: 600;
}
.fnav-row .fnav-dash {
  position: static;
  flex-shrink: 0;
  width: 12px;
  margin-top: 0;
  transition: none;
}
.fnav-row .fnav-dash.is-cur {
  width: 18px;
  margin-top: 0;
}
.fnav-foot {
  display: flex;
  align-items: center;
  gap: 2px;
  padding: 6px 6px 4px 4px;
  margin-top: 4px;
  border-top: 1px solid var(--stroke);
}
.fnav-page {
  padding-left: 4px;
  font-size: var(--fs-xs);
  color: var(--text-3);
  white-space: nowrap;
}
.spacer {
  flex: 1;
}
.fnav-me {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 6px 8px 4px;
  border-top: 1px solid var(--stroke);
}
.fnav-me .avatar {
  width: 18px;
  height: 18px;
  border-radius: 5px;
}
.fnav-forum {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: var(--fs-xs);
  color: var(--text-2);
}
/* 窄窗的刻度只占正文外边距，浮层也留在当前窗格里。 */
@container pane (max-width: 980px) {
  .fnav-zone {
    width: var(--pane-pad);
  }
  .fnav-zone .fnav-dash {
    right: 2px;
    width: min(12px, 55%);
  }
  .fnav-zone .fnav-dash:is(.is-cur, .is-hover) {
    width: min(20px, 80%);
  }
  .fnav-panel {
    right: var(--pane-pad);
    max-width: calc(100% - var(--pane-pad) - 4px);
  }
  .fnav-foot {
    flex-wrap: wrap;
  }
}
</style>
