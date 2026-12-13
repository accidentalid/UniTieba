<script setup lang="ts">
import { ref, computed, watch, nextTick, onMounted, onBeforeUnmount } from 'vue'
import { confirmKey, isImeKey } from '../../lib/keyboard.ts'
import { isTauri } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'
import Icon from '../ui/Icon.vue'
import Avatar from '../ui/Avatar.vue'
import IconButton from '../ui/IconButton.vue'
import TabStrip from './TabStrip.vue'
import TabsPopover from '../overlays/TabsPopover.vue'
import NotificationsPopover from '../overlays/NotificationsPopover.vue'
import SplitPicker from '../overlays/SplitPicker.vue'
import { ws, back, forward, reload, canBack, canForward, toggleSplit, navigate } from '../../stores/workspace.ts'
import { isDark, toggleTheme, toggleNav, navOpen } from '../../stores/settings.ts'
import { ui, togglePopover, openModal, toast } from '../../stores/ui'
import { clearSearchHistory, pushSearchHistory, recentForums, rememberForum, searchHistory } from '../../stores/library'
import { loadTopics, topics } from '../../stores/explore'
import { session } from '../../stores/session'
import { avatarUrl } from '../../lib/format'
import { call } from '../../lib/api'
import { commands, type ForumSearchItem, type TopicItem } from '../../bindings'

/* ---------- 搜索 ---------- */

const q = ref('')
const input = ref<HTMLInputElement | null>(null)
const open = ref(false)
const forced = ref(false)

/** 联想词与匹配的吧（搜索贴吧接口的精确 + 模糊结果）。 */
const suggestions = ref<string[]>([])
const forumMatches = ref<ForumSearchItem[]>([])
let searchTimer = 0

const kw = computed(() => q.value.trim())
const hotTopics = computed(() => topics.value.slice(0, 5))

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

watch(
  () => ui.searchFocus,
  async () => {
    forced.value = true
    await nextTick()
    input.value?.focus()
    input.value?.select()
  }
)

// 输入停顿 250ms 再联想，少发一些无用请求
watch(kw, (word) => {
  clearTimeout(searchTimer)
  if (!word) {
    suggestions.value = []
    forumMatches.value = []
    return
  }
  searchTimer = window.setTimeout(() => void runSuggest(word), 250)
})

async function runSuggest(word: string): Promise<void> {
  try {
    const [words, forums] = await Promise.all([call(commands.searchSuggest(word)), call(commands.searchForums(word))])
    if (kw.value !== word) return // 输入已经变了，这批结果过期
    suggestions.value = words
    forumMatches.value = [forums.exact, ...forums.fuzzy]
      .filter((item): item is ForumSearchItem => item !== null)
      .slice(0, 3)
  } catch {
    // 联想失败不影响「搜索」这一项；在浏览器里联调（没有后端）也会走到这里
    if (kw.value === word) {
      suggestions.value = []
      forumMatches.value = []
    }
  }
}

function onFocus() {
  open.value = true
  // 空状态里的热议话题：第一次展开时拉一次
  if (!topics.value.length) loadTopics().catch(() => undefined)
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
function goForum(forum: ForumSearchItem) {
  rememberForum({ id: forum.forumId, name: forum.forumName, avatar: forum.avatar })
  navigate({ view: 'bar', forumId: forum.forumId })
  resetSearch()
}
function goRecent(forum: { id: number; name: string; avatar: string }) {
  navigate({ view: 'bar', forumId: forum.id })
  resetSearch()
}
function goTopic(topic: TopicItem) {
  // 话题没有独立的接口：按话题名搜帖子
  go(topic.topicName)
}

/* ---------- 窗口控制 ----------
   只在 Tauri 窗口内运行时才渲染并生效；在浏览器里联调时为假。 */

const inTauri = isTauri()
const appWindow = inTauri ? getCurrentWindow() : null

const maximized = ref(false)
const maximizeLabel = computed(() => (maximized.value ? '向下还原' : '最大化'))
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
  if (appWindow) void runWindowAction(appWindow.minimize(), '最小化失败')
}
function toggleMaximizeWindow(): void {
  clearWinControlState()
  if (appWindow) void runWindowAction(appWindow.toggleMaximize(), '切换窗口状态失败')
}
function closeWindow(): void {
  clearWinControlState()
  if (appWindow) void runWindowAction(appWindow.close(), '关闭窗口失败')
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
            @keydown.enter="confirmKey($event, go)"
            @keydown.esc="!isImeKey($event) && blurSearch()"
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
              <button v-for="h in searchHistory" :key="h" class="pop-item" type="button" @click="go(h)">
                <Icon name="history" :size="16" class="muted" />
                <span class="grow">{{ h }}</span>
              </button>
              <div v-if="!searchHistory.length" class="empty" style="padding: 18px">暂无搜索历史</div>
              <template v-if="recentForums.length">
                <div class="pop-section">常逛的吧</div>
                <button
                  v-for="f in recentForums.slice(0, 4)"
                  :key="f.id"
                  class="pop-item"
                  type="button"
                  @click="goRecent(f)"
                >
                  <Avatar :src="f.avatar" :name="f.name" :size="18" :radius="4" />
                  <span class="grow">{{ f.name }}</span>
                </button>
              </template>
              <template v-if="hotTopics.length">
                <div class="pop-section">热议话题</div>
                <button v-for="(t, i) in hotTopics" :key="t.topicId" class="pop-item" type="button" @click="goTopic(t)">
                  <span class="rank num">{{ i + 1 }}</span>
                  <span class="grow">{{ t.topicName }}</span>
                  <span class="badge" :class="t.tag === 1 ? 'badge-new' : 'badge-hot'">{{
                    t.tag === 1 ? '新' : '热'
                  }}</span>
                </button>
              </template>
            </template>
            <template v-else>
              <button class="pop-item" type="button" @click="go()">
                <Icon name="search" :size="16" class="muted" />
                <span class="grow">搜索“{{ kw }}”</span>
              </button>
              <template v-if="forumMatches.length">
                <div class="pop-section">贴吧</div>
                <button v-for="f in forumMatches" :key="f.forumId" class="pop-item" type="button" @click="goForum(f)">
                  <Avatar :src="f.avatar" :name="f.forumNameShow || f.forumName" :size="18" :radius="4" />
                  <span class="grow">{{ f.forumNameShow || f.forumName }}</span>
                  <span class="muted num">{{ f.postNum }} 帖</span>
                </button>
              </template>
              <template v-if="suggestions.length">
                <div class="pop-section">联想词</div>
                <button v-for="s in suggestions.slice(0, 6)" :key="s" class="pop-item" type="button" @click="go(s)">
                  <Icon name="search" :size="16" class="muted" />
                  <span class="grow">{{ s }}</span>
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
        @click="onToggleTheme"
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

      <button v-if="!session.user" class="btn btn-sm tb-login" type="button" @click="openModal('login')">登录</button>
      <div v-else class="tb-pop-anchor" data-popover-root>
        <button class="tb-avatar" type="button" :title="session.user.name" @click="togglePopover('notifications')">
          <Avatar :src="avatarUrl(session.user.portrait)" :name="session.user.name" :size="30" :radius="15" />
        </button>
        <Transition name="pop">
          <NotificationsPopover v-if="ui.popover === 'notifications'" />
        </Transition>
      </div>

      <div v-if="inTauri" class="win-controls" @pointerleave="hoveredWinBtn = null">
        <button
          class="win-btn"
          :class="{ 'is-hover': hoveredWinBtn === 'min' }"
          type="button"
          title="最小化"
          aria-label="最小化"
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
          title="关闭"
          aria-label="关闭"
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
.muted {
  color: var(--text-3);
  font-size: var(--fs-xs);
}
</style>
