<script setup lang="ts">
import { ref, computed, watch, nextTick, onMounted, onBeforeUnmount } from 'vue'
import { isTauri } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'
import Icon from '../ui/Icon.vue'
import IconButton from '../ui/IconButton.vue'
import TabStrip from './TabStrip.vue'
import TabsPopover from '../overlays/TabsPopover.vue'
import NotificationsPopover from '../overlays/NotificationsPopover.vue'
import SplitPicker from '../overlays/SplitPicker.vue'
import {
  ws,
  back,
  forward,
  reload,
  canBack,
  canForward,
  toggleSplit,
  openThread,
  navigate
} from '../../stores/workspace.js'
import { isDark, toggleTheme, toggleNav, navOpen } from '../../stores/settings.js'
import { ui, togglePopover, openModal, toast } from '../../stores/ui'
import { unreadCount, content, clearSearchHistory, pushSearchHistory } from '../../stores/content.js'
import { CURRENT_USER, HOT_TOPICS, FORUMS, THREADS } from '../../lib/data.js'

/* ---------- 搜索 ---------- */

const q = ref('')
const input = ref<HTMLInputElement | null>(null)
const open = ref(false)
const forced = ref(false)

function openField() {
  forced.value = true
  nextTick(() => input.value?.focus())
}
function onBlur(e: FocusEvent) {
  const r = e.relatedTarget
  if (r && r instanceof Element && r.closest('.tb-search')) return
  open.value = false
  forced.value = false
}
function blurSearch() {
  input.value?.blur()
}

const kw = computed(() => q.value.trim().toLowerCase())
const forumMatches = computed(() => FORUMS.filter((f) => f.displayName.toLowerCase().includes(kw.value)).slice(0, 3))
const threadMatches = computed(() =>
  THREADS.filter((t) => !t.isPinned && t.title.toLowerCase().includes(kw.value)).slice(0, 5)
)

watch(
  () => ui.searchFocus,
  async () => {
    forced.value = true
    await nextTick()
    input.value?.focus()
    input.value?.select()
  }
)

function onFocus() {
  open.value = true
}
function resetSearch() {
  q.value = ''
  open.value = false
  forced.value = false
}
function go(text?: string) {
  const s = (text ?? q.value).trim()
  if (!s) return
  pushSearchHistory(s)
  navigate({ view: 'search', q: s, cat: 'all' })
  resetSearch()
  input.value?.blur()
}
function goForum(f: { id: string }) {
  navigate({ view: 'bar', forumId: f.id })
  resetSearch()
}
function goTopic(t: { threadId?: string; query?: string }) {
  if (t.threadId) openThread(t.threadId)
  else if (t.query) go(t.query)
  else return
  resetSearch()
}

/* ---------- 窗口控制 ----------
   只在 Tauri 窗口内运行时才渲染并生效；在浏览器里联调时为假。 */

const inTauri = isTauri()
const appWindow = inTauri ? getCurrentWindow() : null

const maximized = ref(false)
const maximizeLabel = computed(() => (maximized.value ? '向下还原' : '最大化'))
let unlistenResize: (() => void) | undefined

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
  if (appWindow) void runWindowAction(appWindow.minimize(), '最小化失败')
}
function toggleMaximizeWindow(): void {
  if (appWindow) void runWindowAction(appWindow.toggleMaximize(), '切换窗口状态失败')
}
function closeWindow(): void {
  if (appWindow) void runWindowAction(appWindow.close(), '关闭窗口失败')
}

onMounted(async () => {
  if (!appWindow) return
  await refreshMaximized()
  // 拖动边缘、双击标题栏、Win + 方向键都会改变窗口状态，统一监听 resize 来刷新图标
  unlistenResize = await appWindow.onResized(() => {
    void refreshMaximized()
  })
})
onBeforeUnmount(() => {
  unlistenResize?.()
})
</script>

<template>
  <header class="titlebar" data-tauri-drag-region>
    <button
      class="tb-brand"
      type="button"
      :title="navOpen ? '收起侧栏 (Ctrl+B)' : '展开侧栏 (Ctrl+B)'"
      :aria-label="navOpen ? '收起侧栏' : '展开侧栏'"
      @click="toggleNav()"
    >
      <span class="brand-mark">
        <Icon name="brandChat" :size="15" class="brand-logo" />
        <Icon :name="navOpen ? 'navContract' : 'navExpand'" :size="16" class="brand-action" />
      </span>
    </button>
    <div class="tb-nav">
      <IconButton icon="back" title="后退 (Alt+←)" :disabled="!canBack" @click="back()" />
      <IconButton icon="forward" title="前进 (Alt+→)" :disabled="!canForward" @click="forward()" />
      <IconButton icon="refresh" title="刷新 (Ctrl+R)" :class="{ spin: ui.refreshing }" @click="reload()" />
    </div>
    <TabStrip />

    <div class="tb-right">
      <IconButton class="tb-search-btn" icon="search" title="搜索 (Ctrl+K)" @click="openField" />
      <div class="tb-search" :class="{ 'is-open': open, 'is-force': forced }" data-popover-root>
        <div class="input">
          <Icon name="search" :size="16" />
          <input
            ref="input"
            v-model="q"
            placeholder="搜索帖子、贴吧"
            spellcheck="false"
            @focus="onFocus"
            @blur="onBlur"
            @keydown.enter="go()"
            @keydown.esc="blurSearch()"
          />
          <button v-if="q" class="tb-search-clear" type="button" title="清空" @mousedown.prevent @click="q = ''">
            <Icon name="dismissCircle" :size="16" />
          </button>
          <span v-else class="kbd">Ctrl K</span>
        </div>
        <Transition name="pop">
          <div v-if="open" class="popover tb-search-pop scroll" @mousedown.prevent>
            <template v-if="!kw">
              <div class="pop-head">
                搜索历史
                <button class="btn btn-ghost btn-xs" type="button" @click="clearSearchHistory()">清空</button>
              </div>
              <button v-for="h in content.searchHistory" :key="h" class="pop-item" type="button" @click="go(h)">
                <Icon name="history" :size="16" class="muted" />
                <span class="grow">{{ h }}</span>
              </button>
              <div v-if="!content.searchHistory.length" class="empty" style="padding: 18px">暂无搜索历史</div>
              <div class="pop-section">热议话题</div>
              <button
                v-for="t in HOT_TOPICS.slice(0, 5)"
                :key="t.rank"
                class="pop-item"
                type="button"
                @click="goTopic(t)"
              >
                <span class="rank num">{{ t.rank }}</span>
                <span class="grow">{{ t.title }}</span>
                <span class="badge" :class="'badge-' + t.badgeType">{{ t.badge }}</span>
              </button>
            </template>
            <template v-else>
              <button class="pop-item" type="button" @click="go()">
                <Icon name="search" :size="16" class="muted" />
                <span class="grow">搜索“{{ q.trim() }}”</span>
              </button>
              <template v-if="forumMatches.length">
                <div class="pop-section">贴吧</div>
                <button v-for="f in forumMatches" :key="f.id" class="pop-item" type="button" @click="goForum(f)">
                  <img :src="f.avatar" alt="" style="width: 18px; height: 18px; border-radius: 4px" />
                  <span class="grow">{{ f.displayName }}</span>
                </button>
              </template>
              <template v-if="threadMatches.length">
                <div class="pop-section">帖子</div>
                <button
                  v-for="t in threadMatches"
                  :key="t.id"
                  class="pop-item"
                  type="button"
                  @click="goTopic({ threadId: t.id })"
                >
                  <Icon name="comment" :size="16" class="muted" />
                  <span class="grow">{{ t.title }}</span>
                </button>
              </template>
            </template>
          </div>
        </Transition>
      </div>

      <div class="tb-pop-anchor" data-popover-root>
        <IconButton
          :icon="ws.split ? 'splitFilled' : 'split'"
          title="分屏 (Ctrl+\)"
          :active="ws.split"
          @click="toggleSplit()"
        />
        <Transition name="pop">
          <SplitPicker v-if="ui.popover === 'split'" />
        </Transition>
      </div>

      <IconButton
        :icon="isDark() ? 'sun' : 'moon'"
        :title="isDark() ? '切换到浅色' : '切换到深色'"
        @click="toggleTheme()"
      />

      <div class="tb-pop-anchor" data-popover-root>
        <IconButton
          icon="tabsOverview"
          title="所有标签页"
          :active="ui.popover === 'tabs'"
          @click="togglePopover('tabs')"
        />
        <Transition name="pop">
          <TabsPopover v-if="ui.popover === 'tabs'" />
        </Transition>
      </div>

      <button v-if="ui.loggedOut" class="btn btn-sm tb-login" type="button" @click="openModal('login')">登录</button>
      <div v-else class="tb-pop-anchor" data-popover-root>
        <button class="tb-avatar" type="button" title="通知与账号" @click="togglePopover('notifications')">
          <img :src="CURRENT_USER.avatar" alt="" />
          <span v-if="unreadCount" class="tb-badge num">{{ unreadCount }}</span>
        </button>
        <Transition name="pop">
          <NotificationsPopover v-if="ui.popover === 'notifications'" />
        </Transition>
      </div>

      <div v-if="inTauri" class="win-controls">
        <button class="win-btn" type="button" title="最小化" aria-label="最小化" @click="minimizeWindow">
          <Icon name="winMin" :size="14" />
        </button>
        <button
          class="win-btn"
          type="button"
          :title="maximizeLabel"
          :aria-label="maximizeLabel"
          @click="toggleMaximizeWindow"
        >
          <Icon :name="maximized ? 'winRestore' : 'winMax'" :size="12" />
        </button>
        <button class="win-btn close" type="button" title="关闭" aria-label="关闭" @click="closeWindow">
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
.tb-search-pop {
  left: 0;
  right: 0;
  max-height: 420px;
}
.tb-search-btn {
  display: none;
}
/* narrow windows: the search field collapses into a button; it overlays the
   strip while focused */
@container app (max-width: 1180px) {
  .tb-search:not(.is-force) {
    display: none;
  }
  .tb-search-btn {
    display: inline-grid;
  }
  .tb-search.is-force {
    position: absolute;
    left: 0;
    top: 50%;
    transform: translateY(-50%);
    width: min(300px, 46cqw);
    margin: 0;
    z-index: 5;
  }
}
.rank {
  width: 18px;
  text-align: center;
  font-weight: 700;
  color: var(--text-3);
}
.pop-item:nth-of-type(2) .rank,
.pop-item:nth-of-type(3) .rank {
  color: var(--hot);
}
</style>
