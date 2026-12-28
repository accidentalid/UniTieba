<script setup lang="ts">
import { t } from '../../lib/i18n.ts'
import { ref, computed, onMounted, onBeforeUnmount } from 'vue'
import { isTauri } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'
import Icon from '../ui/Icon.vue'
import Avatar from '../ui/Avatar.vue'
import IconButton from '../ui/IconButton.vue'
import TabStrip from './TabStrip.vue'
import TabsPopover from '../overlays/TabsPopover.vue'
import SplitPicker from '../overlays/SplitPicker.vue'
import { ws, activeRoute, back, forward, reload, canBack, canForward, toggleSplit } from '../../stores/workspace.ts'
import { isDark, toggleTheme, toggleNav, navOpen } from '../../stores/settings.ts'
import { ui, togglePopover, openModal, toast } from '../../stores/ui'
import { session } from '../../stores/session'
import { avatarUrl } from '../../lib/format'
import { canUseMini, openMini } from '../../mini/host.ts'

/* ---------- 窗口控制 ----------
   只在 Tauri 窗口内运行时才渲染并生效；在浏览器里联调时为假。 */

const inTauri = isTauri()
const appWindow = inTauri ? getCurrentWindow() : null

const maximized = ref(false)
const maximizeLabel = computed(() => (maximized.value ? t('向下还原', 'Restore') : t('最大化', 'Maximize')))
type WinBtn = 'min' | 'max' | 'close'
const hoveredWinBtn = ref<WinBtn | null>(null)
let unlistenWindow: Array<() => void> = []

function clearWinControlState(): void {
  hoveredWinBtn.value = null
  const active = document.activeElement
  if (active instanceof HTMLElement && active.closest('.win-controls')) {
    active.blur()
  }
}

function onWinBtnLeave(btn: WinBtn): void {
  if (hoveredWinBtn.value === btn) hoveredWinBtn.value = null
}

function onWindowStateDrop(): void {
  hoveredWinBtn.value = null
}

async function refreshMaximized(): Promise<void> {
  if (!appWindow) return
  maximized.value = await appWindow.isMaximized()
}

// 窗口操作被拒绝（如权限不足）时提示一下，不让 Promise 拒绝变成未处理异常
async function runWindowAction(action: Promise<void>, failText: string): Promise<void> {
  try {
    await action
  } catch {
    toast(failText, { icon: 'info' })
  }
}
function minimizeWindow(): void {
  clearWinControlState()
  if (appWindow) void runWindowAction(appWindow.minimize(), t('最小化失败', 'Could not minimize the window'))
}
function toggleMaximizeWindow(): void {
  clearWinControlState()
  if (appWindow)
    void runWindowAction(appWindow.toggleMaximize(), t('切换窗口状态失败', 'Could not change the window state'))
}
function closeWindow(): void {
  clearWinControlState()
  if (appWindow) void runWindowAction(appWindow.close(), t('关闭窗口失败', 'Could not close the window'))
}

function onToggleTheme(event: MouseEvent): void {
  const target = event.currentTarget
  if (target instanceof HTMLElement) {
    const rect = target.getBoundingClientRect()
    toggleTheme({ x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 })
    return
  }
  toggleTheme({ x: event.clientX, y: event.clientY })
}

onMounted(async () => {
  window.addEventListener('blur', onWindowStateDrop)
  window.addEventListener('pointercancel', onWindowStateDrop)
  document.addEventListener('visibilitychange', onWindowStateDrop)
  if (!appWindow) return
  await refreshMaximized()
  // 拖动边缘、跨 DPI 屏切换或失焦后刷新最大化状态并清理窗口按钮残余焦点与悬浮态
  unlistenWindow = await Promise.all([
    appWindow.onResized(() => {
      clearWinControlState()
      void refreshMaximized()
    }),
    appWindow.onFocusChanged(() => {
      clearWinControlState()
    }),
    appWindow.onScaleChanged(() => {
      clearWinControlState()
      void refreshMaximized()
    })
  ])
})
onBeforeUnmount(() => {
  window.removeEventListener('blur', onWindowStateDrop)
  window.removeEventListener('pointercancel', onWindowStateDrop)
  document.removeEventListener('visibilitychange', onWindowStateDrop)
  for (const unlisten of unlistenWindow) unlisten()
  unlistenWindow = []
})
</script>

<template>
  <header class="titlebar" data-tauri-drag-region>
    <button
      class="tb-brand"
      type="button"
      :title="
        navOpen
          ? t('收起侧栏 (Ctrl+B)', 'Collapse sidebar (Ctrl+B)')
          : t('展开侧栏 (Ctrl+B)', 'Expand sidebar (Ctrl+B)')
      "
      :aria-label="navOpen ? t('收起侧栏', 'Collapse sidebar') : t('展开侧栏', 'Expand sidebar')"
      @click="toggleNav()"
    >
      <span class="brand-mark">
        <Icon name="brandChat" :size="15" class="brand-logo" />
        <Icon :name="navOpen ? 'navContract' : 'navExpand'" :size="16" class="brand-action" />
      </span>
    </button>
    <div class="tb-nav">
      <IconButton icon="back" :title="t('后退 (Alt+←)', 'Back (Alt+←)')" :disabled="!canBack" @click="back()" />
      <IconButton
        icon="forward"
        :title="t('前进 (Alt+→)', 'Forward (Alt+→)')"
        :disabled="!canForward"
        @click="forward()"
      />
      <IconButton
        icon="refresh"
        :title="t('刷新 (Ctrl+R)', 'Refresh (Ctrl+R)')"
        :class="{ spin: ui.refreshing }"
        @click="reload()"
      />
    </div>
    <TabStrip />

    <div class="tb-right">
      <IconButton
        icon="search"
        :title="t('搜索 (Ctrl+K)', 'Search (Ctrl+K)')"
        data-popover-root
        :active="ui.popover === 'search'"
        @click="togglePopover('search')"
      />
      <div class="tb-pop-anchor" data-popover-root>
        <IconButton
          :icon="ws.split ? 'splitFilled' : 'split'"
          :title="t('分屏 (Ctrl+\\)', 'Split view (Ctrl+\\)')"
          :active="ws.split"
          @click="toggleSplit()"
        />
        <Transition name="pop">
          <SplitPicker v-if="ui.popover === 'split'" />
        </Transition>
      </div>

      <IconButton
        v-if="canUseMini(activeRoute(ws.focused))"
        icon="newWindow"
        :title="t('用迷你窗阅读', 'Open in mini window')"
        @click="openMini()"
      />
      <IconButton
        :icon="isDark() ? 'sun' : 'moon'"
        :title="isDark() ? t('切换到浅色', 'Switch to light mode') : t('切换到深色', 'Switch to dark mode')"
        @click="onToggleTheme"
      />

      <div class="tb-pop-anchor" data-popover-root>
        <IconButton
          icon="tabsOverview"
          :title="t('所有标签页', 'All tabs')"
          :active="ui.popover === 'tabs'"
          @click="togglePopover('tabs')"
        />
        <Transition name="pop">
          <TabsPopover v-if="ui.popover === 'tabs'" />
        </Transition>
      </div>

      <button v-if="!session.user" class="btn btn-sm tb-login" type="button" @click="openModal('login')">
        {{ t('登录', 'Log in') }}
      </button>
      <button v-else class="tb-avatar" type="button" :title="session.user.name" @click="openModal('account')">
        <Avatar :src="avatarUrl(session.user.portrait)" :name="session.user.name" :size="30" :radius="15" />
      </button>

      <div v-if="inTauri" class="win-controls" @pointerleave="hoveredWinBtn = null">
        <button
          class="win-btn"
          :class="{ 'is-hover': hoveredWinBtn === 'min' }"
          type="button"
          :title="t('最小化', 'Minimize')"
          :aria-label="t('最小化', 'Minimize')"
          @pointerenter="hoveredWinBtn = 'min'"
          @pointerleave="onWinBtnLeave('min')"
          @mousedown.prevent
          @click="minimizeWindow"
        >
          <Icon name="winMin" :size="14" />
        </button>
        <button
          class="win-btn"
          :class="{ 'is-hover': hoveredWinBtn === 'max' }"
          type="button"
          :title="maximizeLabel"
          :aria-label="maximizeLabel"
          @pointerenter="hoveredWinBtn = 'max'"
          @pointerleave="onWinBtnLeave('max')"
          @mousedown.prevent
          @click="toggleMaximizeWindow"
        >
          <Icon :name="maximized ? 'winRestore' : 'winMax'" :size="12" />
        </button>
        <button
          class="win-btn close"
          :class="{ 'is-hover': hoveredWinBtn === 'close' }"
          type="button"
          :title="t('关闭', 'Close')"
          :aria-label="t('关闭', 'Close')"
          @pointerenter="hoveredWinBtn = 'close'"
          @pointerleave="onWinBtnLeave('close')"
          @mousedown.prevent
          @click="closeWindow"
        >
          <Icon name="winClose" :size="14" />
        </button>
      </div>
    </div>
  </header>
</template>

<style scoped>
.tb-login {
  margin: 0 6px;
}
</style>
