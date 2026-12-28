<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue'
import EmoticonPicker from '../components/thread/EmoticonPicker.vue'
import Icon from '../components/ui/Icon.vue'
import IconButton from '../components/ui/IconButton.vue'
import { forumLabel } from '../lib/format.ts'
import { t } from '../lib/i18n.ts'
import { confirmKey, isImeKey } from '../lib/keyboard.ts'
import { useMini } from './controller.ts'
import { defaultPreferences, pageTitle, type Channel } from './model.ts'
import MiniEntry from './MiniEntry.vue'

const m = useMini()
const channels: Channel[] = ['recommended', 'following', 'hot']
const sliders = ref(false)
const adjust = ref<HTMLButtonElement>()
const panel = ref<HTMLElement>()
const tabs = ref<HTMLElement>()
const replyInput = ref<HTMLTextAreaElement>()
const picker = ref<InstanceType<typeof EmoticonPicker>>()
const reading = computed(() => m.kind === 'thread')
const home = computed(() => (m.loggedIn ? 'recommended' : 'hot'))
const canReply = computed(() => reading.value && m.replyEnabled && m.loggedIn && !m.sending && !!m.draft.trim())

async function insertEmoticon(code: string) {
  const input = replyInput.value
  if (!input || m.sending || m.hidden || m.docked) return
  const { selectionStart: start, selectionEnd: end } = input
  m.draft = m.draft.slice(0, start) + code + m.draft.slice(end)
  await nextTick()
  if (replyInput.value !== input || m.hidden || m.docked) return
  input.focus({ preventScroll: true })
  input.setSelectionRange(start + code.length, start + code.length)
}

watch(
  () => m.sending,
  (sending) => {
    if (sending) picker.value?.close()
  }
)

function sendReply() {
  if (canReply.value) void m.submitReply()
}

function resetOpacity() {
  m.opacity = defaultPreferences.opacity
  m.background = defaultPreferences.background
}

async function toggleSliders(event: MouseEvent) {
  sliders.value = !sliders.value
  if (sliders.value && event.detail === 0) {
    await nextTick()
    panel.value?.querySelector('input')?.focus()
  }
}

function dismissSliders(event: Event) {
  const target = event.target
  if (target instanceof Node && !panel.value?.contains(target) && !adjust.value?.contains(target)) {
    sliders.value = false
  }
}

function shortcut(e: KeyboardEvent) {
  if (isImeKey(e) || e.defaultPrevented || m.hidden || m.docked) return
  const key = e.key.toLowerCase()
  if (e.key === 'Escape' && picker.value?.close()) {
    e.preventDefault()
    return
  }
  if (e.key === 'Escape' && sliders.value) {
    sliders.value = false
    adjust.value?.focus()
  } else if (e.altKey && e.key === 'ArrowLeft') m.back()
  else if (e.altKey && e.key === 'ArrowRight') m.forward()
  else if (e.ctrlKey && key === 't') m.newTab()
  else if (e.ctrlKey && key === 'w') m.closeTab(m.activeId)
  else if (e.ctrlKey && key === 'tab' && m.tabs.length > 1) {
    const index = m.tabs.findIndex((tab) => tab.id === m.activeId)
    const next = m.tabs[(index + (e.shiftKey ? -1 : 1) + m.tabs.length) % m.tabs.length]
    if (next) m.select(next.id)
  } else if ((e.ctrlKey && key === 'r') || e.key === 'F5') {
    if (!m.loading) m.refresh()
  } else return
  e.preventDefault()
}

function scrollTabs(e: WheelEvent) {
  if (tabs.value && Math.abs(e.deltaY) > Math.abs(e.deltaX)) tabs.value.scrollLeft += e.deltaY
}

watch(
  () => [m.activeId, m.docked, m.hidden],
  () => {
    sliders.value = false
    tabs.value?.querySelector('.tab-slot.selected')?.scrollIntoView({ block: 'nearest', inline: 'nearest' })
  },
  { flush: 'post' }
)
onMounted(() => window.addEventListener('keydown', shortcut))
onUnmounted(() => window.removeEventListener('keydown', shortcut))
</script>

<template>
  <div
    class="mini-shell"
    :data-edge="m.dockEdge"
    :class="{ 'is-hidden': m.hidden && !m.docked, 'is-docked': m.docked }"
    :style="{ '--mini-ink': m.opacity / 100, '--mini-paper': m.background + '%' }"
    @pointerdown.capture="dismissSliders"
    @focusin="dismissSliders"
  >
    <button
      v-if="m.docked"
      class="grip"
      type="button"
      :aria-label="t('展开迷你窗', 'Show mini window')"
      @click="m.wake()"
    />
    <div
      v-show="!m.docked"
      class="mini-frame"
      :inert="m.hidden || m.docked"
      @animationend.self="m.dockEdge = undefined"
    >
      <header class="chrome">
        <div class="tools" data-tauri-drag-region>
          <IconButton
            icon="chevronLeft"
            :title="t('后退 (Alt+←)', 'Back (Alt+←)')"
            :disabled="!m.canBack"
            @click="m.back()"
          />
          <IconButton
            icon="chevronRight"
            :title="t('前进 (Alt+→)', 'Forward (Alt+→)')"
            :disabled="!m.canForward"
            @click="m.forward()"
          />
          <div class="drag" data-tauri-drag-region />
          <IconButton
            :icon="m.stealth ? 'eyeOff' : 'eye'"
            :active="m.stealth"
            :aria-pressed="m.stealth"
            :title="
              m.stealth
                ? t('关闭隐身模式', 'Turn off stealth mode')
                : t('隐身模式 · 鼠标移出时隐藏', 'Stealth mode · Hide when the pointer leaves')
            "
            @click="m.stealth = !m.stealth"
          />
          <button
            ref="adjust"
            class="icon-btn"
            :class="{ 'is-active': sliders }"
            type="button"
            :aria-expanded="sliders"
            :title="t('调整透明度', 'Adjust opacity')"
            :aria-label="t('调整透明度', 'Adjust opacity')"
            @click="toggleSliders"
          >
            <Icon name="sliders" />
          </button>
          <IconButton
            :icon="m.pinned ? 'pinFilled' : 'pin'"
            :active="m.pinned"
            :aria-pressed="m.pinned"
            :title="m.pinned ? t('取消置顶', 'Stop keeping on top') : t('窗口置顶', 'Always on top')"
            @click="m.togglePin()"
          />
          <IconButton icon="winMin" :size="15" :title="t('最小化', 'Minimize')" @click="m.minimize()" />
          <IconButton
            icon="winClose"
            :size="15"
            class="close-window"
            :title="t('关闭迷你窗', 'Close mini window')"
            @click="m.close()"
          />
        </div>
        <div class="strip" data-tauri-drag-region>
          <div ref="tabs" class="tabs" role="tablist" :aria-label="t('标签页', 'Tabs')" @wheel="scrollTabs">
            <div
              v-for="tab in m.tabs"
              :key="tab.id"
              class="tab-slot"
              :class="{ selected: tab.id === m.activeId }"
              @auxclick.middle.prevent="m.closeTab(tab.id)"
            >
              <button
                class="tab-link"
                role="tab"
                type="button"
                :aria-selected="tab.id === m.activeId"
                :title="tab.title"
                @click="m.select(tab.id)"
              >
                <Icon :name="tab.id === m.activeId && reading ? 'bookFilled' : 'brandChat'" :size="15" />
                <span class="truncate">{{ tab.title }}</span>
              </button>
              <IconButton
                class="close-tab"
                icon="closeSm"
                :size="12"
                :title="t('关闭标签页 (Ctrl+W)', 'Close tab (Ctrl+W)')"
                @click="m.closeTab(tab.id)"
              />
            </div>
          </div>
          <IconButton
            icon="plus"
            :size="17"
            btn-size="sm"
            :title="t('新建标签页 (Ctrl+T)', 'New tab (Ctrl+T)')"
            @click="m.newTab()"
          />
        </div>
      </header>
      <div class="paper">
        <nav class="location" :aria-label="t('浏览', 'Browse')">
          <template v-if="m.kind === 'feed'">
            <template v-if="m.loggedIn">
              <button
                v-for="channel in channels"
                :key="channel"
                class="channel"
                type="button"
                :aria-current="channel === m.channel ? 'page' : undefined"
                @click="m.feed(channel)"
              >
                {{ pageTitle({ kind: 'feed', channel }) }}
              </button>
            </template>
            <template v-else>
              <Icon name="flame" :size="16" class="accent" />
              <strong>{{ m.title }}</strong>
              <span class="guest">{{ t('游客', 'Guest') }}</span>
            </template>
          </template>
          <template v-else>
            <IconButton icon="home" :size="16" btn-size="sm" :title="t('首页', 'Home')" @click="m.feed(home)" />
            <Icon name="chevronRight" :size="11" />
            <button v-if="reading && m.forum" class="forum-link truncate" type="button" @click="m.openForum(m.forum)">
              {{ forumLabel(m.forum) }}
            </button>
            <strong v-else class="truncate">{{ reading ? m.title : forumLabel(m.forum || m.title) }}</strong>
          </template>
          <div class="spacer" />
          <IconButton
            icon="refresh"
            :disabled="m.loading"
            :size="16"
            btn-size="sm"
            :title="t('刷新 (Ctrl+R)', 'Refresh (Ctrl+R)')"
            @click="m.refresh()"
          />
          <IconButton
            icon="popOut"
            :size="16"
            btn-size="sm"
            :title="t('在主窗口继续', 'Continue in main window')"
            @click="m.toMain()"
          />
        </nav>
        <main class="list scroll" data-mini-scroll :aria-busy="m.loading">
          <h1 v-if="reading" class="selectable">{{ m.title }}</h1>
          <button
            v-if="m.hasPrevious"
            type="button"
            class="btn btn-sm btn-ghost more"
            :disabled="m.loading"
            @click="m.previous()"
          >
            <Icon name="chevronUp" :size="14" />{{ t('加载更早的回复', 'Load earlier replies') }}
          </button>
          <MiniEntry
            v-for="item in m.items"
            :key="m.activeId + ':' + m.kind + ':' + item.id"
            :item="item"
            :reading="reading"
            @open="m.open(item)"
            @forum="m.openForum(item.forum)"
          />
          <div v-if="m.error" class="status" role="alert">
            <Icon name="alertTriangle" :size="20" />
            <p>{{ m.error }}</p>
            <button type="button" class="btn btn-sm" :disabled="m.loading" @click="m.refresh()">
              {{ t('重新加载', 'Reload') }}
            </button>
          </div>
          <div v-else-if="m.loading" role="status" class="status">
            <span class="loading" />{{ t('加载中…', 'Loading…') }}
          </div>
          <div v-else-if="!m.items.length" role="status" class="status">
            <Icon name="inboxEmpty" :size="24" />{{ t('暂无内容', 'Nothing here yet') }}
          </div>
          <button v-if="!m.loading && m.hasMore" class="btn btn-sm btn-ghost more" type="button" @click="m.more()">
            {{ t('加载更多', 'Load more') }}<Icon name="chevronDown" :size="14" />
          </button>
          <button v-else-if="!m.loading" class="btn btn-sm btn-ghost more" type="button" @click="m.toMain()">
            <Icon name="popOut" :size="14" />{{ t('在主窗口继续', 'Continue in main window') }}
          </button>
        </main>
        <footer v-if="reading && m.replyEnabled" class="mini-reply">
          <p v-if="m.replyNotice" role="status" class="reply-notice">{{ m.replyNotice }}</p>
          <div v-if="m.loggedIn" :key="m.activeId + ':' + m.threadId" class="reply-row">
            <EmoticonPicker
              v-if="!m.hidden && !m.docked"
              ref="picker"
              compact
              :disabled="m.sending"
              @select="insertEmoticon"
            />
            <textarea
              ref="replyInput"
              v-model="m.draft"
              rows="1"
              :readonly="m.sending"
              :aria-label="t('回复主题', 'Reply to thread')"
              :placeholder="t('回复主题…', 'Reply to thread…')"
              :title="t('文字和贴吧表情 · Ctrl+Enter 发送', 'Text and Tieba emoticons · Ctrl+Enter to send')"
              @keydown.ctrl.enter="confirmKey($event, sendReply)"
            />
            <button
              type="button"
              class="btn btn-primary btn-sm"
              :title="t('发送回复 (Ctrl+Enter)', 'Send reply (Ctrl+Enter)')"
              :disabled="!canReply"
              @click="sendReply"
            >
              <Icon v-if="!m.sending" name="send" :size="14" />
              {{ m.sending ? t('发送中…', 'Sending…') : t('发送', 'Send') }}
            </button>
          </div>
          <button v-else type="button" class="btn btn-sm btn-ghost" @click="m.login()">
            <Icon name="popOut" :size="14" />{{ t('去主窗口登录', 'Open main window to log in') }}
          </button>
        </footer>
      </div>
      <section v-if="sliders" ref="panel" class="adjustments" :aria-label="t('调整透明度', 'Adjust opacity')">
        <label
          >{{ t('内容透明度', 'Content') }}<input v-model.number="m.opacity" type="range" min="15" max="100" /><output
            >{{ m.opacity }}%</output
          ></label
        >
        <label
          >{{ t('背景透明度', 'Background')
          }}<input v-model.number="m.background" type="range" min="0" max="100" /><output
            >{{ m.background }}%</output
          ></label
        >
        <button class="btn btn-xs btn-ghost" type="button" @click="resetOpacity">
          <Icon name="reset" :size="13" />{{ t('恢复默认', 'Reset') }}
        </button>
      </section>
    </div>
  </div>
</template>

<style scoped>
/* 窗口底色由这里分层绘制。透明度弹层始终可读，隐藏时保留鼠标命中区域。 */
:global(body:has(.mini-shell)) {
  background: transparent;
}
.mini-shell,
.mini-frame {
  position: relative;
  height: 100%;
  overflow: hidden;
  border-radius: var(--radius-md);
}
.mini-frame {
  display: flex;
  flex-direction: column;
}
.mini-frame::after {
  content: '';
  position: absolute;
  pointer-events: none;
  inset: 0;
  border-radius: inherit;
  box-shadow: inset 0 0 0 1px var(--stroke-strong);
  opacity: var(--mini-paper);
}
.mini-shell:not(.is-docked) {
  background: color-mix(in srgb, var(--bg-canvas) 1%, transparent);
}
.is-hidden .mini-frame {
  opacity: 0;
}
.is-docked {
  border-radius: 0;
}
.grip {
  display: grid;
  place-items: center;
  width: 100%;
  height: 100%;
  background: color-mix(in srgb, var(--text-2) 68%, transparent);
  border-radius: var(--radius-pill);
}
.grip::after {
  content: '';
  width: var(--space-xs);
  height: calc(2 * var(--space-xl));
  border-radius: var(--radius-pill);
  background: var(--bg-surface);
}
/* 原生窗口改尺寸与事件到达的顺序不固定。窄条里不显示正文，展开时把手仍保持原大小。 */
@media (width < 120px) {
  .mini-frame {
    visibility: hidden;
  }
}
@media (width >= 120px) {
  .grip {
    position: absolute;
    inset-block-start: 37.5%;
    left: 0;
    width: var(--space-md);
    height: 25%;
  }
  [data-edge='right'] .grip {
    left: auto;
    right: 0;
  }
  /* 只移动内容，外层始终接收鼠标，避免滑入过程中反复触发离开。 */
  .mini-shell[data-edge]:not(.is-docked) .mini-frame {
    --slide-from: calc(var(--space-md) - 100%);
    animation: mini-reveal var(--dur-2) var(--ease-out);
  }
  .mini-shell[data-edge='right']:not(.is-docked) .mini-frame {
    --slide-from: calc(100% - var(--space-md));
  }
}
@keyframes mini-reveal {
  from {
    transform: translate3d(var(--slide-from), 0, 0);
    clip-path: inset(37.5% 0 round var(--radius-md));
    opacity: 0.55;
  }
  70% {
    clip-path: inset(0 round var(--radius-md));
    opacity: 1;
  }
  to {
    transform: translate3d(0, 0, 0);
    clip-path: inset(0 round var(--radius-md));
  }
}
.chrome {
  background: color-mix(in srgb, var(--bg-chrome) var(--mini-paper), transparent);
}
.tools,
.strip,
.location,
.tabs,
.tab-slot,
.tab-link {
  display: flex;
  align-items: center;
  min-width: 0;
}
.tools,
.strip,
.location,
.mini-reply,
.list {
  opacity: var(--mini-ink);
}
.tools {
  height: calc(var(--space-xl) + var(--space-md));
  padding-inline: var(--space-xs);
}
.tools .close-window:hover {
  color: var(--on-accent);
  background: var(--danger);
}
.drag,
.spacer {
  flex: 1;
  align-self: stretch;
}
.drag {
  cursor: grab;
}
.strip {
  height: 32px;
  padding-inline: var(--space-sm);
  gap: var(--space-xs);
}
.tabs {
  gap: var(--space-xs);
  height: 100%;
  overflow-x: auto;
  scrollbar-width: none;
}
.tab-slot {
  flex: 0 1 auto;
  max-width: min(164px, 62vw);
  min-width: min(104px, 32vw);
  height: 100%;
  padding-inline: var(--space-sm) var(--space-xs);
  border-radius: var(--radius-sm) var(--radius-sm) 0 0;
  color: var(--text-2);
}
.tab-slot:hover {
  background: var(--bg-subtle);
}
.selected,
.selected:hover {
  color: var(--text-1);
  background: color-mix(in srgb, var(--bg-canvas) var(--mini-paper), transparent);
}
.tab-link {
  flex: 1;
  height: 100%;
  gap: var(--space-xs);
  font-size: var(--fs-xs);
  font-weight: 500;
}
.tabs .tab-link:focus-visible {
  outline-offset: -2px;
}
.selected .tab-link {
  font-weight: 600;
}
.selected .icon,
.accent {
  color: var(--accent);
}
.tabs .close-tab {
  width: 20px;
  height: 20px;
  border-radius: var(--radius-xs);
}
.truncate {
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
}
.paper {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
  background: color-mix(in srgb, var(--bg-canvas) var(--mini-paper), transparent);
}
.location {
  gap: var(--space-xs);
  font-size: var(--fs-sm);
  padding: var(--space-xs) var(--space-sm) var(--space-xs) var(--space-md);
  border-bottom: 1px solid var(--stroke);
  color: var(--text-2);
}
.location strong,
.forum-link {
  color: var(--text-1);
  font-weight: 600;
}
.guest {
  font-size: var(--fs-2xs);
  color: var(--text-3);
  padding-inline: var(--space-xs);
}
.channel {
  position: relative;
  padding: var(--space-xs);
  white-space: nowrap;
}
.channel[aria-current='page'] {
  color: var(--text-1);
  font-weight: 600;
}
.channel[aria-current='page']::after {
  position: absolute;
  content: '';
  height: 2px;
  bottom: calc(-1 * var(--space-xs));
  inset-inline: var(--space-xs);
  background: var(--accent);
  border-radius: var(--radius-pill);
}
.channel:hover,
.forum-link:hover {
  color: var(--accent);
}
.list {
  flex: 1;
  min-height: 0;
  padding-inline: var(--space-xs);
  padding-bottom: var(--space-sm);
  overflow-anchor: none;
}
.list h1 {
  padding: var(--space-lg) var(--space-sm) 0;
  font-size: var(--fs-lg);
  line-height: 1.5;
  font-family: var(--font-display);
  font-weight: 650;
  overflow-wrap: anywhere;
}
.more {
  width: 100%;
  margin-block: var(--space-sm);
}
.mini-reply {
  flex: none;
  padding: var(--space-sm) var(--space-md);
  border-top: 1px solid var(--stroke);
  text-align: center;
}
.reply-notice {
  margin-bottom: var(--space-xs);
  max-height: 4.5em;
  overflow-y: auto;
  overflow-wrap: anywhere;
  color: var(--text-2);
  font-size: var(--fs-xs);
  text-align: left;
}
.reply-row {
  display: flex;
  align-items: flex-end;
  gap: var(--space-sm);
}
.reply-row textarea {
  flex: 1;
  min-width: 0;
  max-height: min(6.8em, 25vh);
  field-sizing: content;
  resize: none;
  scrollbar-width: thin;
  padding: var(--space-xs) var(--space-sm);
  background: var(--bg-subtle);
  border: 0;
  border-radius: var(--radius-sm);
  font-size: var(--fs-sm);
  line-height: 1.55;
}
.reply-row textarea:focus {
  outline: 1px solid var(--accent);
  box-shadow: 0 0 0 2px var(--accent-ring);
}
.reply-row textarea::placeholder {
  color: var(--text-3);
}
.status {
  display: grid;
  justify-items: center;
  gap: var(--space-sm);
  padding: var(--space-xl) var(--space-md);
  text-align: center;
  font-size: var(--fs-sm);
  color: var(--text-3);
  overflow-wrap: anywhere;
}
.loading {
  width: var(--space-lg);
  height: var(--space-lg);
  border: 2px solid var(--accent-border);
  border-top-color: var(--accent);
  border-radius: 50%;
  animation: spin 0.8s linear infinite;
}
@keyframes spin {
  to {
    transform: rotate(1turn);
  }
}
.adjustments {
  position: absolute;
  right: var(--space-md);
  top: calc(var(--space-xl) + var(--space-md));
  display: grid;
  gap: var(--space-sm);
  width: min(272px, 100% - var(--space-xl));
  background: var(--bg-surface);
  box-shadow: var(--shadow-pop);
  border-radius: var(--radius-md);
  padding: var(--space-md);
  font-size: var(--fs-sm);
}
.adjustments label {
  display: grid;
  grid-template-columns: 6em 1fr 4ch;
  align-items: center;
  gap: var(--space-sm);
  height: var(--space-xl);
}
.adjustments input {
  accent-color: var(--accent);
  min-width: 0;
  margin: 0;
  cursor: pointer;
}
.adjustments output {
  text-align: right;
  color: var(--text-2);
  font-size: var(--fs-xs);
  font-variant-numeric: tabular-nums;
}
.adjustments button {
  justify-self: end;
}
</style>
