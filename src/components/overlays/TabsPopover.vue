<script setup>
import Icon from '../ui/Icon.vue'
import { ws, tabsIn, tabTitle, tabIcon, activateTab, closeTab, newTab, toggleSplit } from '../../stores/workspace.js'
import { closePopover } from '../../stores/ui'

function go(id) {
  activateTab(id)
  closePopover()
}
function add() {
  newTab(ws.focused)
  closePopover()
}
</script>

<template>
  <div class="popover tabs-pop" style="width: 320px">
    <div class="pop-head">
      所有标签页
      <span class="muted" style="font-weight: 400; font-size: var(--fs-xs)">{{ ws.tabs.length }} 个</span>
    </div>
    <div class="scroll" style="max-height: 380px">
      <template v-for="pane in ['left', 'right']" :key="pane">
        <template v-if="pane === 'left' || ws.split">
          <div v-if="ws.split" class="pop-section">{{ pane === 'left' ? '左侧窗格' : '右侧窗格' }}</div>
          <div
            v-for="t in tabsIn(pane)"
            :key="t.id"
            class="pop-item"
            :class="{ 'is-current': t.active && ws.focused === pane }"
            role="button"
            tabindex="0"
            @click="go(t.id)"
            @keydown.enter="go(t.id)"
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
            <button class="icon-btn icon-btn-sm" type="button" title="关闭" @click.stop="closeTab(t.id)">
              <Icon name="closeSm" :size="13" />
            </button>
          </div>
        </template>
      </template>
    </div>
    <div class="pop-actions">
      <button class="btn btn-sm" type="button" @click="add"><Icon name="newTab" :size="16" />新建标签页</button>
      <button
        class="btn btn-sm"
        type="button"
        @click="
          () => {
            toggleSplit()
            closePopover()
          }
        "
      >
        <Icon :name="ws.split ? 'sideClose' : 'split'" :size="16" />{{ ws.split ? '关闭分屏' : '开启分屏' }}
      </button>
    </div>
  </div>
</template>
