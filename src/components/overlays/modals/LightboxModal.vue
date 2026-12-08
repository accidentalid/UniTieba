<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch, type PropType } from 'vue'
import Icon from '../../ui/Icon.vue'
import { closeModal, toast } from '../../../stores/ui'
import { copyText, openExternal } from '../../../lib/external'

const props = defineProps({
  images: { type: Array as PropType<string[]>, default: () => [] },
  index: { type: Number, default: 0 }
})

const i = ref(props.index)
const scale = ref(1)
const rot = ref(0)
const list = computed(() => props.images.filter(Boolean))
const src = computed(() => list.value[i.value] ?? '')
const hasMany = computed(() => list.value.length > 1)

function go(d: number) {
  if (!hasMany.value) return
  i.value = (i.value + d + list.value.length) % list.value.length
  scale.value = 1
  rot.value = 0
}

function zoom(f: number) {
  scale.value = Math.min(4, Math.max(0.4, Math.round(scale.value * f * 10) / 10))
}

function openOrigin() {
  if (src.value) openExternal(src.value)
}

async function copyLink() {
  if (!src.value) return
  const ok = await copyText(src.value)
  toast(ok ? '已复制图片链接' : '复制失败', { icon: ok ? 'check' : 'info' })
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
    scale.value = 1
    rot.value = 0
  }
)
</script>

<template>
  <div class="lb" @wheel.prevent="onWheel">
    <img v-if="src" class="lb-img" :src="src" :style="{ transform: `scale(${scale}) rotate(${rot}deg)` }" alt="" />
    <button v-if="hasMany" class="icon-btn lb-nav prev" type="button" @click="go(-1)">
      <Icon name="chevronLeft" :size="22" />
    </button>
    <button v-if="hasMany" class="icon-btn lb-nav next" type="button" @click="go(1)">
      <Icon name="chevronRight" :size="22" />
    </button>
    <button class="icon-btn lb-close" type="button" title="关闭 (Esc)" @click="closeModal()">
      <Icon name="close" :size="20" />
    </button>
    <div class="lb-bar">
      <button class="icon-btn" type="button" title="缩小" @click="zoom(0.8)"><Icon name="zoomOut" :size="18" /></button>
      <span class="num lb-zoom">{{ Math.round(scale * 100) }}%</span>
      <button class="icon-btn" type="button" title="放大" @click="zoom(1.25)"><Icon name="zoomIn" :size="18" /></button>
      <span class="lb-sep" />
      <button class="icon-btn" type="button" title="旋转 (R)" @click="rot = (rot + 90) % 360">
        <Icon name="rotateRight" :size="18" />
      </button>
      <button class="icon-btn" type="button" title="复制图片链接" :disabled="!src" @click="copyLink">
        <Icon name="copy" :size="18" />
      </button>
      <button class="icon-btn" type="button" title="在浏览器打开原图" :disabled="!src" @click="openOrigin">
        <Icon name="download" :size="18" />
      </button>
      <template v-if="hasMany">
        <span class="lb-sep" />
        <span class="num lb-count">{{ i + 1 }} / {{ list.length }}</span>
      </template>
    </div>
  </div>
</template>

<style scoped>
.lb {
  position: relative;
  display: grid;
  place-items: center;
  max-width: calc(100vw - 32px);
  max-height: calc(100vh - 32px);
}
.lb-img {
  max-width: calc(100vw - 32px);
  max-height: calc(100vh - 120px);
  border-radius: var(--radius-sm);
  transition: transform var(--dur-2) var(--ease-out);
  box-shadow: var(--shadow-lg);
}
.lb-nav,
.lb-close {
  position: absolute;
  color: #fff;
  background: rgba(0, 0, 0, 0.35);
}
.lb-nav:hover,
.lb-close:hover {
  background: rgba(0, 0, 0, 0.6);
  color: #fff;
}
.lb-nav {
  top: 50%;
  transform: translateY(-50%);
}
.prev {
  left: 12px;
}
.next {
  right: 12px;
}
.lb-close {
  top: 12px;
  right: 12px;
}
.lb-bar {
  position: absolute;
  bottom: 14px;
  left: 50%;
  transform: translateX(-50%);
  display: flex;
  align-items: center;
  gap: 2px;
  padding: 4px 6px;
  border-radius: var(--radius-pill);
  background: rgba(20, 22, 28, 0.75);
  color: #fff;
  backdrop-filter: blur(8px);
}
.lb-bar .icon-btn {
  color: #fff;
}
.lb-bar .icon-btn:hover {
  background: rgba(255, 255, 255, 0.15);
}
.lb-zoom,
.lb-count {
  font-size: var(--fs-xs);
  min-width: 44px;
  text-align: center;
}
.lb-sep {
  width: 1px;
  height: 16px;
  background: rgba(255, 255, 255, 0.25);
  margin: 0 4px;
}
</style>
