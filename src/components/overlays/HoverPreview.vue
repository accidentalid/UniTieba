<script setup lang="ts">
import { ref, onMounted, onBeforeUnmount } from 'vue'
import { ui, type HoverPreviewState } from '../../stores/ui'
import { settings } from '../../stores/settings.ts'
import { ws } from '../../stores/workspace.ts'

const el = ref<HTMLImageElement | null>(null)
let timer = 0

function onOver(e: MouseEvent) {
  if (!(e.target instanceof Element)) return
  const t = e.target.closest<HTMLElement>('[data-preview]')
  const src = t?.dataset.preview
  if (!src || !settings.hoverImagePreview || settings.noImageMode || ws.drag) return
  clearTimeout(timer)
  timer = window.setTimeout(() => {
    ui.hoverPreview = { src, x: e.clientX, y: e.clientY }
  }, 220)
}
function onMove(e: MouseEvent) {
  if (ws.drag) {
    clearTimeout(timer)
    ui.hoverPreview = null
    return
  }
  if (!ui.hoverPreview) return
  ui.hoverPreview.x = e.clientX
  ui.hoverPreview.y = e.clientY
}
function onOut(e: Event) {
  if (e.type !== 'scroll' && (!(e.target instanceof Element) || !e.target.closest('[data-preview]'))) return
  clearTimeout(timer)
  ui.hoverPreview = null
}

onMounted(() => {
  window.addEventListener('mouseover', onOver)
  window.addEventListener('mousemove', onMove)
  window.addEventListener('mouseout', onOut)
  window.addEventListener('scroll', onOut, true)
})
onBeforeUnmount(() => {
  clearTimeout(timer)
  window.removeEventListener('mouseover', onOver)
  window.removeEventListener('mousemove', onMove)
  window.removeEventListener('mouseout', onOut)
  window.removeEventListener('scroll', onOut, true)
})

function style(p: HoverPreviewState) {
  const w = el.value ? el.value.offsetWidth : 360
  const h = el.value ? el.value.offsetHeight : 300
  let x = p.x + 18
  if (x + w > window.innerWidth - 12) x = p.x - w - 18
  const y = Math.max(12, Math.min(p.y + 16, window.innerHeight - h - 12))
  return { left: x + 'px', top: y + 'px' }
}
</script>

<template>
  <Teleport to="body">
    <Transition name="fade">
      <img
        v-if="ui.hoverPreview"
        ref="el"
        class="hover-preview"
        :src="ui.hoverPreview.src"
        :style="style(ui.hoverPreview)"
        alt=""
      />
    </Transition>
  </Teleport>
</template>
