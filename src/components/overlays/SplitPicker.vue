<script setup>
import Icon from '../ui/Icon.vue'
import {
  ws,
  tabsIn,
  tabTitle,
  tabIcon,
  current,
  moveTab,
  createTab,
  swapPanes,
  resetRatio,
  closeSplit
} from '../../stores/workspace.ts'
import { closePopover } from '../../stores/ui'

function pick(id) {
  moveTab(id, 'right', -1, { activate: true })
  closePopover()
}
function fresh() {
  createTab('right', { view: 'newtab' }, { activate: true })
  closePopover()
}
function duplicate() {
  const t = ws.tabs.find((x) => x.pane === 'left' && x.active)
  createTab('right', t ? current(t) : { view: 'home' }, { activate: true })
  closePopover()
}
function run(fn) {
  fn()
  closePopover()
}
</script>

<template>
  <div class="popover split-picker" style="width: 300px">
    <div class="pop-head">
      分屏 <span class="muted" style="font-weight: 400; font-size: var(--fs-xs)">拖动分隔线调整比例</span>
    </div>
    <div class="pop-section">将标签页移到右侧窗格</div>
    <div class="scroll" style="max-height: 220px">
      <button
        v-for="t in tabsIn('left')"
        :key="t.id"
        class="pop-item"
        :class="{ 'is-current': t.active }"
        type="button"
        @click="pick(t.id)"
      >
        <img
          v-if="tabIcon(t).kind === 'forum'"
          class="avatar"
          :src="tabIcon(t).avatar"
          style="width: 16px; height: 16px; border-radius: 4px"
          alt=""
        />
        <Icon v-else :name="tabIcon(t).name" :size="16" class="muted" />
        <span class="grow">{{ tabTitle(t) }}</span>
        <Icon name="sideOpen" :size="14" class="muted" />
      </button>
    </div>
    <div class="pop-actions">
      <button class="btn btn-sm" type="button" @click="fresh"><Icon name="newTab" :size="16" />新建标签页</button>
      <button class="btn btn-sm" type="button" @click="duplicate"><Icon name="copy" :size="16" />复制当前页</button>
    </div>
    <div style="border-top: 1px solid var(--stroke); margin: 4px 6px 2px" />
    <button class="pop-item" type="button" @click="run(swapPanes)">
      <Icon name="swap" :size="16" class="muted" /><span class="grow">交换两侧窗格</span>
    </button>
    <button class="pop-item" type="button" @click="run(resetRatio)">
      <Icon name="autofit" :size="16" class="muted" /><span class="grow">恢复 50 / 50</span>
    </button>
    <button class="pop-item" type="button" @click="run(closeSplit)">
      <Icon name="sideClose" :size="16" class="muted" /><span class="grow">关闭分屏（合并标签页）</span
      ><span class="kbd">Ctrl \</span>
    </button>
  </div>
</template>
