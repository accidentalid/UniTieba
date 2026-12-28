<script setup lang="ts">
import { t } from '../../lib/i18n.ts'
import PopoverTab from './PopoverTab.vue'
import Icon from '../ui/Icon.vue'
import { ws, tabsIn, activateTab, closeTab, newTab, toggleSplit } from '../../stores/workspace.ts'
import { closePopover } from '../../stores/ui.ts'

function go(id: string) {
  activateTab(id)
  closePopover()
}
function add() {
  newTab(ws.focused)
  closePopover()
}
function toggleSplitAndClose() {
  toggleSplit()
  closePopover()
}
</script>

<template>
  <div class="popover tabs-pop" style="width: 320px">
    <div class="pop-head">
      {{ t('所有标签页', 'All tabs') }}
      <span class="muted" style="font-weight: 400; font-size: var(--fs-xs)">{{
        t(`${ws.tabs.length} 个`, String(ws.tabs.length))
      }}</span>
    </div>
    <div class="scroll" style="max-height: 380px">
      <template v-for="pane in ['left', 'right'] as const" :key="pane">
        <template v-if="pane === 'left' || ws.split">
          <div v-if="ws.split" class="pop-section">
            {{ pane === 'left' ? t('左侧窗格', 'Left pane') : t('右侧窗格', 'Right pane') }}
          </div>
          <div
            v-for="tab in tabsIn(pane)"
            :key="tab.id"
            class="pop-item"
            :class="{ 'is-current': tab.active && ws.focused === pane }"
            role="button"
            tabindex="0"
            @click="go(tab.id)"
            @keydown.enter="go(tab.id)"
          >
            <PopoverTab :tab="tab" />
            <button
              class="icon-btn icon-btn-sm"
              type="button"
              :title="t('关闭', 'Close')"
              @click.stop="closeTab(tab.id)"
            >
              <Icon name="closeSm" :size="13" />
            </button>
          </div>
        </template>
      </template>
    </div>
    <div class="pop-actions">
      <button class="btn btn-sm" type="button" @click="add">
        <Icon name="newTab" :size="16" />{{ t('新建标签页', 'New tab') }}
      </button>
      <button class="btn btn-sm" type="button" @click="toggleSplitAndClose">
        <Icon :name="ws.split ? 'sideClose' : 'split'" :size="16" />{{
          ws.split ? t('关闭分屏', 'Close split view') : t('开启分屏', 'Split view')
        }}
      </button>
    </div>
  </div>
</template>
