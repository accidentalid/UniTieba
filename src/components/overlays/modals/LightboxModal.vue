<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch, type PropType } from 'vue'
import Icon from '../../ui/Icon.vue'
import { closeModal, toast } from '../../../stores/ui'
import { copyImage, copyText, openExternal } from '../../../lib/external'
import { errorMessage } from '../../../lib/api'

const props = defineProps({
  images: { type: Array as PropType<string[]>, default: () => [] },
  index: { type: Number, default: 0 }
})

const i = ref(props.index)
const scale = ref(1)
const rot = ref(0)
const offset = ref({ x: 0, y: 0 })
const panning = ref(false)
const copyingImage = ref(false)
let panStart = { x: 0, y: 0, ox: 0, oy: 0 }

const list = computed(() => props.images.filter(Boolean))
const src = computed(() => list.value[i.value] ?? '')
const hasMany = computed(() => list.value.length > 1)

const imgStyle = computed(() => ({
  transform: `translate3d(${offset.value.x}px, ${offset.value.y}px, 0) scale(${scale.value}) rotate(${rot.value}deg)`
}))

function resetTransform() {
  scale.value = 1
  rot.value = 0
  offset.value = { x: 0, y: 0 }
}

function go(d: number) {
  if (!hasMany.value) return
  i.value = (i.value + d + list.value.length) % list.value.length
  resetTransform()
}

function zoom(f: number) {
  const next = Math.min(4, Math.max(0.4, Math.round(scale.value * f * 10) / 10))
  scale.value = next
  if (next <= 1) offset.value = { x: 0, y: 0 }
}

function startPan(e: PointerEvent) {
  if (e.button !== 0 || scale.value <= 1) return
  panning.value = true
  panStart = { x: e.clientX, y: e.clientY, ox: offset.value.x, oy: offset.value.y }
  ;(e.currentTarget as HTMLElement | null)?.setPointerCapture?.(e.pointerId)
}

function movePan(e: PointerEvent) {
  if (!panning.value) return
  offset.value = {
    x: panStart.ox + (e.clientX - panStart.x),
    y: panStart.oy + (e.clientY - panStart.y)
  }
}

function endPan() {
  panning.value = false
}

function openOrigin() {
  if (src.value) openExternal(src.value)
}

async function copyLink() {
  if (!src.value) return
  const ok = await copyText(src.value)
  toast(ok ? '已复制图片链接' : '复制失败', { icon: ok ? 'check' : 'info' })
}

async function copyImg() {
  if (!src.value || copyingImage.value) return
  copyingImage.value = true
  try {
    await copyImage(src.value)
    toast('已复制图片', { icon: 'image' })
  } catch (err) {
    toast(errorMessage(err), { icon: 'info' })
  } finally {
    copyingImage.value = false
  }
}

function onKey(e: KeyboardEvent) {
  if (e.key === 'ArrowLeft') go(-1)
  else if (e.key === 'ArrowRight') go(1)
  else if (e.key === '+' || e.key === '=') zoom(1.25)
  else if (e.key === '-') zoom(0.8)
  else if (e.key.toLowerCase() === 'r') rot.value = (rot.value + 90) % 360
}

function onWheel(e: WheelEvent) {
  zoom(e.deltaY < 0 ? 1.08 : 0.925)
}

onMounted(() => window.addEventListener('keydown', onKey))
onBeforeUnmount(() => window.removeEventListener('keydown', onKey))
watch(
  () => props.images,
  () => {
    i.value = Math.min(Math.max(0, props.index), Math.max(0, list.value.length - 1))
    resetTransform()
  }
)
</script>

<template>
  <div class="lb" @wheel.prevent="onWheel" @pointerdown.self="closeModal()">
    <button class="icon-btn lb-close" type="button" title="关闭 (Esc)" @click="closeModal()">
      <Icon name="close" :size="20" />
    </button>

    <button v-if="hasMany" class="icon-btn lb-nav prev" type="button" title="上一张 (←)" @click="go(-1)">
      <Icon name="chevronLeft" :size="22" />
    </button>
    <button v-if="hasMany" class="icon-btn lb-nav next" type="button" title="下一张 (→)" @click="go(1)">
      <Icon name="chevronRight" :size="22" />
    </button>

    <div class="lb-stage" @pointerdown.self="closeModal()">
      <img
        v-if="src"
        class="lb-img"
        :class="{ 'is-zoomed': scale > 1, 'is-panning': panning }"
        :src="src"
        :data-full-src="src"
        :style="imgStyle"
        alt=""
        draggable="false"
        @pointerdown="startPan"
        @pointermove="movePan"
        @pointerup="endPan"
        @pointercancel="endPan"
        @dblclick="resetTransform"
      />
    </div>

    <div class="lb-bar-wrap" @pointerdown.self="closeModal()">
      <div class="lb-bar">
        <button class="icon-btn" type="button" title="缩小 (-)" @click="zoom(0.8)">
          <Icon name="zoomOut" :size="18" />
        </button>
        <button class="lb-zoom-btn num" type="button" title="重置比例 (双击图片)" @click="resetTransform">
          {{ Math.round(scale * 100) }}%
        </button>
        <button class="icon-btn" type="button" title="放大 (+)" @click="zoom(1.25)">
          <Icon name="zoomIn" :size="18" />
        </button>
        <span class="lb-sep" />
        <button class="icon-btn" type="button" title="旋转 (R)" @click="rot = (rot + 90) % 360">
          <Icon name="rotateRight" :size="18" />
        </button>
        <button class="icon-btn" type="button" title="复制图片" :disabled="!src || copyingImage" @click="copyImg">
          <Icon name="copy" :size="18" />
        </button>
        <button class="icon-btn" type="button" title="复制图片链接" :disabled="!src" @click="copyLink">
          <Icon name="link" :size="18" />
        </button>
        <button class="icon-btn" type="button" title="在浏览器打开原图" :disabled="!src" @click="openOrigin">
          <Icon name="popOut" :size="18" />
        </button>
        <template v-if="hasMany">
          <span class="lb-sep" />
          <span class="num lb-count">{{ i + 1 }} / {{ list.length }}</span>
        </template>
      </div>
    </div>
  </div>
</template>

<style scoped>
.lb {
  position: relative;
  width: 100%;
  height: 100%;
  display: grid;
  grid-template-rows: minmax(0, 1fr) auto;
  justify-items: center;
  align-items: center;
  gap: 14px;
  padding: 20px 24px 22px;
}
.lb-stage {
  width: 100%;
  height: 100%;
  min-width: 0;
  min-height: 0;
  display: grid;
  place-items: center;
  overflow: hidden;
}
.lb-img {
  max-width: calc(100vw - 160px);
  max-height: calc(100vh - 136px);
  object-fit: contain;
  border-radius: var(--radius-sm);
  transition: transform var(--dur-2) var(--ease-out);
  box-shadow: var(--shadow-lg);
  user-select: none;
}
.lb-img.is-zoomed {
  cursor: grab;
}
.lb-img.is-panning {
  cursor: grabbing;
  transition: none;
}
.lb-nav,
.lb-close {
  position: absolute;
  z-index: 2;
  width: 38px;
  height: 38px;
  color: #fff;
  background: rgba(24, 26, 34, 0.55);
  box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.14);
  backdrop-filter: blur(8px);
}
.lb-nav:hover,
.lb-close:hover {
  background: rgba(24, 26, 34, 0.8);
  color: #fff;
}
.lb-nav {
  top: calc(50% - 26px);
  transform: translateY(-50%);
}
.prev {
  left: 20px;
}
.next {
  right: 20px;
}
.lb-close {
  top: 18px;
  right: 20px;
}
.lb-bar-wrap {
  width: 100%;
  display: flex;
  justify-content: center;
  pointer-events: none;
}
.lb-bar {
  pointer-events: auto;
  z-index: 2;
  display: flex;
  align-items: center;
  gap: 2px;
  padding: 4px 8px;
  border-radius: var(--radius-pill);
  background: rgba(24, 26, 34, 0.82);
  color: #fff;
  box-shadow:
    inset 0 0 0 1px rgba(255, 255, 255, 0.12),
    var(--shadow-md);
  backdrop-filter: blur(10px);
  white-space: nowrap;
}
.lb-bar .icon-btn {
  color: #fff;
}
.lb-bar .icon-btn:hover {
  background: rgba(255, 255, 255, 0.15);
}
.lb-zoom-btn {
  font-size: var(--fs-xs);
  min-width: 48px;
  height: 28px;
  padding: 0 6px;
  border-radius: var(--radius-sm);
  text-align: center;
  color: #fff;
}
.lb-zoom-btn:hover {
  background: rgba(255, 255, 255, 0.14);
}
.lb-count {
  font-size: var(--fs-xs);
  min-width: 44px;
  text-align: center;
}
.lb-sep {
  width: 1px;
  height: 16px;
  background: rgba(255, 255, 255, 0.22);
  margin: 0 4px;
}
</style>
