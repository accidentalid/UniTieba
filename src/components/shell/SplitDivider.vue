<script setup>
import { ref } from 'vue'
import Icon from '../ui/Icon.vue'
import { ws, setRatio, resetRatio, swapPanes, closeSplit } from '../../stores/workspace.js'

const el = ref(null)
const dragging = ref(false)
let rect = null

function start(e) {
  if (e.target.closest('button')) return
  dragging.value = true
  const stage = el.value.parentElement
  rect = stage.getBoundingClientRect()
  el.value.setPointerCapture(e.pointerId)
  move(e)
}
function move(e) {
  if (!dragging.value) return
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
    title="拖动调整比例 · 双击恢复 50 / 50"
    @pointerdown="start"
    @pointermove="move"
    @pointerup="end"
    @pointercancel="end"
    @dblclick="resetRatio()"
  >
    <div class="divider-pill">
      <button class="icon-btn" type="button" title="交换两侧" @click.stop="swapPanes()">
        <Icon name="swap" :size="15" />
      </button>
      <button class="icon-btn" type="button" title="恢复 50 / 50" @click.stop="resetRatio()">
        <Icon name="autofit" :size="15" />
      </button>
      <button class="icon-btn" type="button" title="关闭分屏（合并标签页）" @click.stop="closeSplit()">
        <Icon name="close" :size="15" />
      </button>
    </div>
  </div>
</template>
