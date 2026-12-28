<script setup lang="ts">
import { t } from '../../lib/i18n.ts'
import PopoverTab from './PopoverTab.vue'
import Icon from '../ui/Icon.vue'
import { ws, tabsIn, current, moveTab, createTab, swapPanes, resetRatio, closeSplit } from '../../stores/workspace.ts'
import { closePopover } from '../../stores/ui.ts'

function pick(id: string) {
  moveTab(id, 'right', -1, { activate: true })
  closePopover()
}
function fresh() {
  createTab('right', { view: 'newtab' }, { activate: true })
  closePopover()
}
function duplicate() {
  const tab = ws.tabs.find((x) => x.pane === 'left' && x.active)
  if (createTab('right', current(tab ?? null) ?? { view: 'home' })) closePopover()
}
function run(fn: () => void) {
  fn()
  closePopover()
}
</script>

<template>
  <div class="popover split-picker" style="width: 300px">
    <div class="pop-head">
      {{ t('分屏', 'Split view') }}
      <span class="muted" style="font-weight: 400; font-size: var(--fs-xs)">{{
        t('拖动分隔线调整比例', 'Drag divider to resize')
      }}</span>
    </div>
    <div class="pop-section">{{ t('将标签页移到右侧窗格', 'Move a tab to the right pane') }}</div>
    <div class="scroll" style="max-height: 220px">
      <button
        v-for="tab in tabsIn('left')"
        :key="tab.id"
        class="pop-item"
        :class="{ 'is-current': tab.active }"
        type="button"
        @click="pick(tab.id)"
      >
        <PopoverTab :tab="tab" />
        <Icon name="sideOpen" :size="14" class="muted" />
      </button>
    </div>
    <div class="pop-actions">
      <button class="btn btn-sm" type="button" @click="fresh">
        <Icon name="newTab" :size="16" />{{ t('新建标签页', 'New tab') }}
      </button>
      <button class="btn btn-sm" type="button" @click="duplicate">
        <Icon name="copy" :size="16" />{{ t('复制当前页', 'Duplicate tab') }}
      </button>
    </div>
    <div style="border-top: 1px solid var(--stroke); margin: 4px 6px 2px" />
    <button class="pop-item" type="button" @click="run(swapPanes)">
      <Icon name="swap" :size="16" class="muted" /><span class="grow">{{ t('交换两侧窗格', 'Swap panes') }}</span>
    </button>
    <button class="pop-item" type="button" @click="run(resetRatio)">
      <Icon name="autofit" :size="16" class="muted" /><span class="grow">{{
        t('恢复 50 / 50', 'Reset to 50/50')
      }}</span>
    </button>
    <button class="pop-item" type="button" @click="run(closeSplit)">
      <Icon name="sideClose" :size="16" class="muted" /><span class="grow">{{
        t('关闭分屏（合并标签页）', 'Merge panes')
      }}</span
      ><span class="kbd">Ctrl \</span>
    </button>
  </div>
</template>
