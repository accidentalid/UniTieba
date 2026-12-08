<script setup>
import { ref, onMounted, onBeforeUnmount } from 'vue'
import { ui } from '../../stores/ui'
import { settings } from '../../stores/settings.ts'
import { ws } from '../../stores/workspace.ts'

const el = ref(null)
let timer = null

function onOver(e) {
  const t = e.target.closest('[data-preview]')
  if (!t || !settings.hoverImagePreview || settings.noImageMode || ws.drag) return
  clearTimeout(timer)
  timer = setTimeout(() => {
    ui.hoverPreview = { src: t.dataset.preview, x: e.clientX, y: e.clientY }
  }, 220)
}
function onMove(e) {
  if (ws.drag) {
    clearTimeout(timer)
    ui.hoverPreview = null
    return
  }
  if (!ui.hoverPreview) return
  ui.hoverPreview.x = e.clientX
  ui.hoverPreview.y = e.clientY
}
function onOut(e) {
  if (!e.target.closest('[data-preview]')) return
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
  window.removeEventListener('mouseover', onOver)
  window.removeEventListener('mousemove', onMove)
  window.removeEventListener('mouseout', onOut)
  window.removeEventListener('scroll', onOut, true)
})

function style(p) {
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
