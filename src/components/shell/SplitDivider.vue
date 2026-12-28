<script setup lang="ts">
import { t } from '../../lib/i18n.ts'
import { ref } from 'vue'
import Icon from '../ui/Icon.vue'
import { setRatio, resetRatio, swapPanes, closeSplit } from '../../stores/workspace.ts'

const el = ref<HTMLDivElement | null>(null)
const dragging = ref(false)
let rect: DOMRect | null = null

function start(e: PointerEvent) {
  if (!el.value?.parentElement || (e.target instanceof Element && e.target.closest('button'))) return
  dragging.value = true
  const stage = el.value.parentElement
  rect = stage.getBoundingClientRect()
  el.value.setPointerCapture(e.pointerId)
  move(e)
}
function move(e: PointerEvent) {
  if (!dragging.value || !rect) return
  const usable = rect.width - 6
  setRatio((e.clientX - rect.left - 3) / usable)
}
function end() {
  dragging.value = false
}
</script>

<template>
  <div
    ref="el"
    class="divider"
    :class="{ 'is-dragging': dragging }"
    :title="t('拖动调整比例 · 双击恢复 50 / 50', 'Drag to resize · Double-click to reset to 50 / 50')"
    @pointerdown="start"
    @pointermove="move"
    @pointerup="end"
    @pointercancel="end"
    @dblclick="resetRatio()"
  >
    <div class="divider-pill">
      <button class="icon-btn" type="button" :title="t('交换两侧', 'Swap panes')" @click.stop="swapPanes()">
        <Icon name="swap" :size="15" />
      </button>
      <button class="icon-btn" type="button" :title="t('恢复 50 / 50', 'Reset to 50 / 50')" @click.stop="resetRatio()">
        <Icon name="autofit" :size="15" />
      </button>
      <button
        class="icon-btn"
        type="button"
        :title="t('关闭分屏（合并标签页）', 'Close split view and merge tabs')"
        @click.stop="closeSplit()"
      >
        <Icon name="close" :size="15" />
      </button>
    </div>
  </div>
</template>
