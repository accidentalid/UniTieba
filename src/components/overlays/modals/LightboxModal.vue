<script setup lang="ts">
import { t } from '../../../lib/i18n.ts'
import { computed, ref, reactive, shallowRef, nextTick, onMounted, onBeforeUnmount, watch } from 'vue'
import Icon from '../../ui/Icon.vue'
import { ui, closeModal, toast } from '../../../stores/ui.ts'
import { copyImage, copyText, openExternal } from '../../../lib/external.ts'
import { useSaveImage } from '../../../composables/useSaveImage.ts'
import { errorMessage } from '../../../lib/api.ts'
import { isImeKey } from '../../../lib/keyboard.ts'
import type { GalleryImage } from '../../../lib/gallery.ts'

const props = withDefaults(
  defineProps<{
    images?: string[]
    index?: number
    gallery?: { frames: GalleryImage[]; owner: number }
  }>(),
  { images: () => [], index: 0 }
)

const frames = computed(
  () => props.gallery?.frames ?? props.images.filter(Boolean).map((url) => ({ url, thumb: url, owner: 0, label: '' }))
)
const current = ref(0)
const all = ref(false)
const active = computed(() => frames.value[current.value])
const src = computed(() => active.value?.url ?? '')
const nearby = computed(() =>
  frames.value
    .map((frame, index) => ({ frame, index }))
    .filter(({ frame }) => all.value || frame.owner === active.value?.owner)
)
const position = computed(() => nearby.value.findIndex((item) => item.index === current.value))
const multiple = computed(() => nearby.value.length > 1)
const crossFloor = computed(() => frames.value.some((frame) => frame.owner !== active.value?.owner))
const showStrip = ref(false)
const strip = ref<HTMLElement | null>(null)
const stage = ref<HTMLElement | null>(null)
const failedThumbs = reactive(new Set<number>())
const failed = ref(false)
const ready = ref(false)
const retry = ref(0)
const { saving, saveImage } = useSaveImage()
const copying = ref(false)

type Fit = 'auto' | 'fit' | 'width' | 'original' | 'custom'
interface State {
  mode: Fit
  ratio: number
  rotation: number
  x: number
  y: number
}
const initial = (): State => ({ mode: 'auto', ratio: 1, rotation: 0, x: 0, y: 0 })
const memory = new Map<number, State>()
const state = ref(initial())
const size = reactive({ width: 1, height: 1 })
const viewport = reactive({ width: 1, height: 1 })
const turned = computed(() => state.value.rotation % 180 !== 0)
const width = computed(() => (turned.value ? size.height : size.width))
const height = computed(() => (turned.value ? size.width : size.height))
const long = computed(() => !turned.value && size.height >= size.width * 1.5)
const mode = computed(() => (state.value.mode === 'auto' ? (long.value ? 'width' : 'fit') : state.value.mode))
const fitScale = computed(() => Math.min(viewport.width / width.value, viewport.height / height.value, 1))
const scale = computed(() => {
  switch (mode.value) {
    case 'width':
      return viewport.width / width.value
    case 'original':
      return 1
    case 'custom':
      return state.value.ratio
    default:
      return fitScale.value
  }
})
const canvas = computed(() => ({
  width: Math.floor(width.value * scale.value) + 'px',
  height: Math.floor(height.value * scale.value) + 'px'
}))
const imgStyle = computed(() => ({
  width: size.width * scale.value + 'px',
  height: size.height * scale.value + 'px',
  transform: 'translate(-50%, -50%) rotate(' + state.value.rotation + 'deg)'
}))
const pan = shallowRef<{ x: number; y: number; left: number; top: number; id: number } | null>(null)
const canPan = computed(
  () => width.value * scale.value > viewport.width + 1 || height.value * scale.value > viewport.height + 1
)
let observer: ResizeObserver | undefined

function measure() {
  const el = stage.value
  if (el) {
    viewport.width = Math.max(1, el.clientWidth)
    viewport.height = Math.max(1, el.clientHeight)
  }
}
function restore() {
  const el = stage.value
  if (!el) return
  el.scrollLeft = state.value.x
  el.scrollTop = state.value.y
}
function keep() {
  const el = stage.value
  if (!ready.value || !el) return
  memory.set(current.value, { ...state.value, x: el.scrollLeft, y: el.scrollTop })
}
function select(index: number) {
  if (index === current.value || !frames.value[index]) return
  keep()
  current.value = index
  state.value = memory.get(index) ?? initial()
  ready.value = false
  failed.value = false
  pan.value = null
}
function go(direction: number) {
  const items = nearby.value
  if (items.length > 1) select(items[(position.value + direction + items.length) % items.length]!.index)
}
function onBlank(e: PointerEvent) {
  const el = stage.value
  if (!el || e.button !== 0) return
  const rect = el.getBoundingClientRect()
  const x = e.clientX - rect.left - el.clientLeft
  const y = e.clientY - rect.top - el.clientTop
  if (x >= 0 && x < el.clientWidth && y >= 0 && y < el.clientHeight) closeModal()
}
function onLoad(e: Event) {
  const img = e.target as HTMLImageElement
  if (img.dataset.frame !== String(current.value)) return
  size.width = img.naturalWidth || 1
  size.height = img.naturalHeight || 1
  measure()
  ready.value = true
  void nextTick(restore)
}
function reset() {
  memory.clear()
  failedThumbs.clear()
  all.value = false
  showStrip.value = false
  const first = props.gallery ? frames.value.findIndex((frame) => frame.owner === props.gallery?.owner) : 0
  current.value = Math.min(Math.max(0, first + props.index), Math.max(0, frames.value.length - 1))
  state.value = initial()
  failed.value = false
  ready.value = false
  retry.value++
}
function reloadImage() {
  failed.value = false
  retry.value++
}
function fit(value: Fit) {
  state.value.mode = value
  if (stage.value) {
    stage.value.scrollTop = 0
    stage.value.scrollLeft = 0
  }
}
function rotate() {
  state.value.rotation = (state.value.rotation + 90) % 360
  fit('auto')
}
function zoom(factor: number, event?: MouseEvent, target?: Fit) {
  const el = stage.value
  if (!el || !ready.value) return
  const box = el.getBoundingClientRect()
  const x = event ? event.clientX - box.left - el.clientLeft : el.clientWidth / 2
  const y = event ? event.clientY - box.top : el.clientHeight / 2
  const old = scale.value
  const u = (el.scrollLeft + x - Math.max(0, el.clientWidth - width.value * old) / 2) / old
  const v = (el.scrollTop + y - Math.max(0, el.clientHeight - height.value * old) / 2) / old
  state.value.ratio = Math.min(
    Math.max(8, viewport.width / width.value),
    Math.max(Math.min(0.1, fitScale.value), old * factor)
  )
  state.value.mode = target ?? 'custom'
  void nextTick(() => {
    el.scrollLeft = u * scale.value - x
    el.scrollTop = v * scale.value - y
  })
}
function toggleSize(e: MouseEvent) {
  if (mode.value === 'original') fit('auto')
  else zoom(1, e, 'original')
}
function wheel(e: WheelEvent) {
  if (!ready.value || (!e.ctrlKey && !e.metaKey && long.value)) return
  e.preventDefault()
  if (e.deltaY) zoom(e.deltaY < 0 ? 1.12 : 1 / 1.12, e)
}
function startPan(e: PointerEvent) {
  const el = stage.value
  if (!canPan.value || !el || e.button !== 0 || e.pointerType === 'touch') return
  const target = e.currentTarget as HTMLElement
  target.setPointerCapture(e.pointerId)
  pan.value = { x: e.clientX, y: e.clientY, left: el.scrollLeft, top: el.scrollTop, id: e.pointerId }
}
function move(e: PointerEvent) {
  const p = pan.value
  const el = stage.value
  if (!p || !el || p.id !== e.pointerId) return
  el.scrollLeft = p.left + p.x - e.clientX
  el.scrollTop = p.top + p.y - e.clientY
}
async function copyLink() {
  const ok = await copyText(src.value)
  toast(ok ? t('已复制图片链接', 'Image link copied') : t('复制失败', 'Copy failed'), { icon: ok ? 'check' : 'info' })
}
async function copyImg() {
  if (!src.value || copying.value) return
  copying.value = true
  try {
    await copyImage(src.value)
    toast(t('已复制图片', 'Image copied'), { icon: 'image' })
  } catch (err) {
    toast(errorMessage(err), { icon: 'info' })
  } finally {
    copying.value = false
  }
}
function onKey(e: KeyboardEvent) {
  if (
    ui.modal?.type !== 'lightbox' ||
    ui.ctx ||
    isImeKey(e) ||
    e.altKey ||
    e.metaKey ||
    e.ctrlKey ||
    e.target instanceof HTMLSelectElement
  )
    return
  const key = e.key.toLowerCase()
  if (key === 'arrowleft') go(-1)
  else if (key === 'arrowright') go(1)
  else if (key === '+' || key === '=') zoom(1.25)
  else if (key === '-') zoom(0.8)
  else if (key === 'r') rotate()
  else if (key === '0') fit('auto')
  else return
  e.preventDefault()
}
watch(() => [props.images, props.gallery, props.index], reset, { immediate: true })
watch(
  [current, all, showStrip],
  () => strip.value?.querySelector('[aria-current="true"]')?.scrollIntoView({ block: 'nearest', inline: 'nearest' }),
  { flush: 'post' }
)
onMounted(() => {
  window.addEventListener('keydown', onKey)
  if (stage.value) {
    measure()
    observer = new ResizeObserver(measure)
    observer.observe(stage.value)
    stage.value.focus({ preventScroll: true })
  }
})
onBeforeUnmount(() => {
  window.removeEventListener('keydown', onKey)
  observer?.disconnect()
})
</script>

<template>
  <div
    class="lb"
    role="dialog"
    aria-modal="true"
    :aria-label="t('看图', 'Image viewer')"
    @pointerdown.self="closeModal()"
  >
    <header class="lb-head">
      <button
        v-if="crossFloor"
        type="button"
        class="scope"
        :aria-pressed="all"
        :title="all ? t('只看当前回复', 'Show only this reply') : t('浏览已加载的全部图片', 'Browse all loaded images')"
        @click="all = !all"
      >
        <Icon name="imageMultiple" :size="16" />{{
          all ? t('全部已加载', 'All loaded images') : t('当前回复', 'This reply')
        }}<Icon name="swap" :size="14" />
      </button>
      <span v-if="active?.label">{{ active.label }}</span>
      <span class="num count">{{ position + 1 }} / {{ nearby.length }}</span>
      <span class="grow" />
      <span v-if="ready" class="num hint">{{ size.width }} × {{ size.height }}</span>
      <button class="icon-btn lb-close" type="button" :title="t('关闭 (Esc)', 'Close (Esc)')" @click="closeModal()">
        <Icon name="close" :size="20" />
      </button>
    </header>
    <button
      v-if="multiple"
      class="icon-btn lb-nav prev"
      type="button"
      :title="t('上一张 (←)', 'Previous image (←)')"
      @click="go(-1)"
    >
      <Icon name="chevronLeft" :size="23" />
    </button>
    <button
      v-if="multiple"
      class="icon-btn lb-nav next"
      type="button"
      :title="t('下一张 (→)', 'Next image (→)')"
      @click="go(1)"
    >
      <Icon name="chevronRight" :size="23" />
    </button>
    <div ref="stage" tabindex="-1" class="lb-stage" @wheel="wheel" @pointerdown.self="onBlank">
      <div
        v-if="!failed && src"
        :style="canvas"
        class="lb-canvas"
        :class="{ pending: !ready, drag: canPan, grabbing: pan }"
      >
        <img
          :key="current + '-' + retry"
          class="lb-img"
          :data-frame="current"
          :src="src"
          :data-full-src="src"
          :style="imgStyle"
          :alt="t(`第 ${position + 1} 张图片`, `Image ${position + 1}`)"
          draggable="false"
          @load="onLoad"
          @error="failed = true"
          @pointerdown="startPan"
          @pointermove="move"
          @lostpointercapture="pan = null"
          @dblclick="toggleSize"
        />
      </div>
      <div v-if="failed || !src" class="lb-error">
        <Icon name="imageOff" :size="30" />{{ t('图片加载失败', 'Failed to load image')
        }}<button type="button" class="scope" @click="reloadImage">
          <Icon name="refresh" :size="15" />{{ t('重新加载', 'Reload') }}
        </button>
      </div>
      <span v-else-if="!ready" class="spinner" />
    </div>
    <div v-if="multiple && showStrip" ref="strip" class="lb-strip">
      <button
        v-for="({ frame, index: frameIndex }, i) in nearby"
        :key="frameIndex"
        type="button"
        :aria-current="current === frameIndex"
        :title="frame.label + ' · ' + t(`第 ${i + 1} 张`, `Image ${i + 1}`)"
        @click="select(frameIndex)"
      >
        <img v-if="frameIndex === current && ready" :src="src" :alt="String(i + 1)" draggable="false" />
        <img
          v-else-if="!failedThumbs.has(frameIndex)"
          :src="frame.thumb"
          :alt="String(i + 1)"
          loading="lazy"
          draggable="false"
          @error="failedThumbs.add(frameIndex)"
        />
        <span v-else class="num">{{ i + 1 }}</span>
      </button>
    </div>
    <footer class="lb-bar">
      <button
        v-if="multiple"
        class="icon-btn"
        type="button"
        :title="t('缩略图', 'Thumbnails')"
        :aria-pressed="showStrip"
        @click="showStrip = !showStrip"
      >
        <Icon name="imageMultiple" :size="18" />
      </button>
      <button
        class="icon-btn"
        type="button"
        :title="t('缩小 (-)', 'Zoom out (-)')"
        :disabled="!ready"
        @click="zoom(0.8)"
      >
        <Icon name="zoomOut" :size="18" />
      </button>
      <button class="lb-zoom-btn num" type="button" :title="t('自动适应 (0)', 'Auto fit (0)')" @click="fit('auto')">
        {{ ready ? Math.max(1, Math.round(scale * 100)) + '%' : '—' }}
      </button>
      <button
        class="icon-btn"
        type="button"
        :title="t('放大 (+)', 'Zoom in (+)')"
        :disabled="!ready"
        @click="zoom(1.25)"
      >
        <Icon name="zoomIn" :size="18" />
      </button>
      <span class="sep" />
      <button type="button" class="scope" :aria-pressed="mode === 'fit'" @click="fit('fit')">
        {{ t('整图', 'Fit') }}
      </button>
      <button
        type="button"
        class="scope"
        :title="
          t(
            '适应宽度，长图滚轮上下阅读，Ctrl + 滚轮缩放',
            'Fit width. Scroll to read tall images. Ctrl + scroll to zoom.'
          )
        "
        :aria-pressed="mode === 'width'"
        @click="fit('width')"
      >
        {{ t('适宽', 'Fit width') }}
      </button>
      <button
        type="button"
        class="scope"
        :title="t('原始尺寸 (双击图片)', 'Actual size (double-click image)')"
        :aria-pressed="mode === 'original'"
        @click="zoom(1, undefined, 'original')"
      >
        {{ t('原大', '1:1') }}
      </button>
      <span class="sep" />
      <button class="icon-btn" type="button" :title="t('旋转 (R)', 'Rotate (R)')" @click="rotate">
        <Icon name="rotateRight" :size="18" />
      </button>
      <button class="icon-btn" type="button" :title="t('复制图片', 'Copy image')" :disabled="copying" @click="copyImg">
        <Icon name="copy" :size="18" />
      </button>
      <button
        class="icon-btn"
        type="button"
        :title="t('保存图片…', 'Save image…')"
        :disabled="saving"
        @click="saveImage(src)"
      >
        <Icon name="download" :size="18" />
      </button>
      <button class="icon-btn" type="button" :title="t('复制图片链接', 'Copy image link')" @click="copyLink">
        <Icon name="link" :size="18" />
      </button>
      <button
        class="icon-btn"
        type="button"
        :title="t('在浏览器打开原图', 'Open original in browser')"
        @click="openExternal(src)"
      >
        <Icon name="popOut" :size="18" />
      </button>
    </footer>
  </div>
</template>
<style scoped>
.lb {
  position: relative;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: var(--space-sm);
  padding: var(--space-sm) var(--space-lg) var(--space-md);
  width: 100%;
  height: 100%;
  color: var(--viewer-text);
  font-size: var(--fs-sm);
  color-scheme: dark;
}
.lb-head,
.lb-bar,
.scope,
.lb-strip,
.lb-error {
  display: flex;
  align-items: center;
}
.lb-head {
  width: 100%;
  gap: var(--space-md);
}
.grow {
  flex: 1;
}
.hint {
  color: var(--viewer-secondary);
  font-size: var(--fs-xs);
}
.lb-stage {
  min-height: 0;
  flex: 1;
  width: calc(100% - 72px);
  display: flex;
  overflow: auto;
  overscroll-behavior: contain;
  scrollbar-gutter: stable both-edges;
  scrollbar-color: var(--viewer-line) transparent;
  scrollbar-width: thin;
  outline: none;
  overflow-anchor: none;
}
.lb-canvas {
  flex: none;
  position: relative;
  overflow: hidden;
  margin: auto;
  cursor: zoom-in;
}
.lb-img {
  position: absolute;
  top: 50%;
  left: 50%;
  max-width: none;
  max-height: none;
  user-select: none;
}
.pending {
  position: absolute;
  visibility: hidden;
  pointer-events: none;
}
.drag {
  cursor: grab;
}
.grabbing {
  cursor: grabbing;
}
.lb-error,
.lb .spinner {
  margin: auto;
}
.lb-error {
  flex-direction: column;
  gap: var(--space-md);
  color: var(--viewer-secondary);
}
.lb-bar,
.lb-strip {
  background: var(--viewer-panel);
  border-radius: var(--radius-lg);
  padding: var(--space-xs);
  gap: var(--space-xs);
  box-shadow: var(--shadow-lg);
  max-width: 100%;
}
.lb-bar {
  flex-wrap: wrap;
  justify-content: center;
}
.lb-strip {
  overflow-x: auto;
  flex: none;
  scrollbar-width: thin;
  scrollbar-color: var(--viewer-line) transparent;
}
.lb-strip button {
  width: 52px;
  height: 42px;
  flex: none;
  overflow: hidden;
  border-radius: var(--radius-sm);
  opacity: 0.68;
}
.lb-strip button[aria-current='true'],
.lb-strip button:hover {
  opacity: 1;
  box-shadow: 0 0 0 2px var(--viewer-text);
}
.lb-strip img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}
.sep {
  height: 18px;
  width: 1px;
  background: var(--viewer-line);
  margin: 0 var(--space-xs);
}
.lb button {
  color: inherit;
}
.lb .icon-btn,
.lb-zoom-btn,
.scope {
  height: 32px;
  border-radius: var(--radius-sm);
}
.lb .icon-btn {
  width: 32px;
}
.lb .scope {
  padding: 0 var(--space-sm);
  gap: var(--space-sm);
}
.lb-zoom-btn {
  min-width: 50px;
}
.lb button:hover,
.lb [aria-pressed='true'],
.lb-head .scope,
.lb-error .scope {
  background: var(--viewer-hover);
}
.lb .lb-nav {
  position: absolute;
  top: 50%;
  transform: translateY(-50%);
  border-radius: var(--radius-pill);
  height: 38px;
  width: 38px;
}
.prev {
  left: var(--space-sm);
}
.next {
  right: var(--space-sm);
}
@media (max-width: 700px) {
  .lb {
    padding-inline: var(--space-xs);
  }
  .lb-bar {
    gap: 0;
  }
  .sep {
    display: none;
  }
}
</style>
