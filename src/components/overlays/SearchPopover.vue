<script setup lang="ts">
import { t } from '../../lib/i18n.ts'
import { computed, ref, watch, onMounted, onBeforeUnmount } from 'vue'
import { isTauri } from '@tauri-apps/api/core'
import Icon from '../ui/Icon.vue'
import Avatar from '../ui/Avatar.vue'
import { forumLabel } from '../../lib/format.ts'
import { confirmKey } from '../../lib/keyboard.ts'
import { tiebaLinkFromText, type TiebaLink } from '../../lib/external'
import { settings } from '../../stores/settings.ts'
import { session } from '../../stores/session.ts'
import { navigate, openThread, threadClick } from '../../stores/workspace.ts'
import { ui, closePopover } from '../../stores/ui.ts'
import {
  clearSearchHistory,
  pushSearchHistory,
  recentForums,
  rememberForum,
  searchHistory
} from '../../stores/library.ts'
import { loadTopics, topics } from '../../stores/explore.ts'

import { call } from '../../lib/api'
import { commands, type ForumSearchItem, type TopicItem } from '../../bindings'

const q = ref('')
const input = ref<HTMLInputElement | null>(null)
const clipboardLink = ref<TiebaLink | null>(null)
const manualLink = computed(() => tiebaLinkFromText(q.value))
const link = computed(() => manualLink.value ?? clipboardLink.value)
const preview = ref<{ title: string; forum: string; floor?: number } | null>(null)
const checking = ref(false)
let acceptClipboard = true
/** 联想词与匹配的吧（搜索贴吧接口的精确 + 模糊结果）。 */
const suggestions = ref<string[]>([])
const forumMatches = ref<ForumSearchItem[]>([])
let searchTimer = 0

const kw = computed(() => q.value.trim())
const hotTopics = computed(() => topics.value.slice(0, 5))

function focus() {
  input.value?.focus({ preventScroll: true })
  input.value?.select()
}
watch(() => ui.searchFocus, focus)
watch(() => session.epoch, closePopover)
watch(
  () => settings.clipboardLinks,
  (enabled) => {
    if (!enabled) discardClipboard()
  }
)
function discardClipboard() {
  acceptClipboard = false
  clipboardLink.value = null
}
function clear() {
  discardClipboard()
  q.value = ''
  focus()
}

onMounted(async () => {
  focus()
  if (!topics.value.length) void loadTopics().catch(() => undefined)
  if (!settings.clipboardLinks) return
  try {
    const text = isTauri() ? await call(commands.readTiebaLink()) : await navigator.clipboard.readText()
    if (acceptClipboard && !q.value && text && settings.clipboardLinks) clipboardLink.value = tiebaLinkFromText(text)
  } catch {
    // 剪贴板被占用、拒绝读取或不是文本，保留手动搜索。
  }
})
onBeforeUnmount(() => {
  acceptClipboard = false
  clearTimeout(searchTimer)
})
watch(q, discardClipboard, { flush: 'sync' })
watch(link, async (target, _, onCleanup) => {
  preview.value = null
  checking.value = false
  if (target?.view !== 'thread') return
  let current = true
  onCleanup(() => {
    current = false
  })
  checking.value = true
  try {
    if (target.commentId) {
      const detail = await call(commands.getComments(target.threadId, target.commentId, 1, true, 'asc'))
      if (current) preview.value = { title: detail.thread.title, forum: detail.forum.name, floor: detail.floor.floor }
    } else {
      const detail = await call(
        commands.getPosts(
          target.threadId,
          target.postId ? 1 : (target.page ?? 1),
          30,
          'asc',
          false,
          false,
          target.postId ?? null
        )
      )
      if (current)
        preview.value = {
          title: detail.thread.title,
          forum: detail.forum.name,
          floor: detail.posts.find((p) => p.id === target.postId)?.floor
        }
    }
  } catch {
    // 标题不可用时，仍可凭帖子编号直接打开。
  } finally {
    if (current) checking.value = false
  }
})
const destination = computed(() => {
  const target = link.value
  if (target?.view !== 'thread') return ''
  const floor = preview.value?.floor
  if (target.commentId)
    return floor ? t(`第 ${floor} 楼 · 楼中楼`, `#${floor} · Nested reply`) : t('指定楼中楼', 'Nested reply')
  if (target.postId) return floor ? t(`第 ${floor} 楼`, `#${floor}`) : t('指定回复', 'Reply')
  return target.page ? t(`第 ${target.page} 页`, `Page ${target.page}`) : ''
})
function direct(event?: MouseEvent) {
  const target = link.value
  if (!target) return
  closePopover()
  if (target.view === 'bar') navigate(target)
  else openThread(target.threadId, { ...target, ...(event ? threadClick(event) : {}) })
}

watch(kw, (word) => {
  clearTimeout(searchTimer)
  suggestions.value = []
  forumMatches.value = []
  if (!word || link.value || /https?:\/\//i.test(word)) return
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

function go(text?: string) {
  if (!text && link.value) {
    direct()
    return
  }
  const word = (text ?? q.value).trim()
  if (!word) return
  pushSearchHistory(word)
  closePopover()
  navigate({ view: 'search', q: word, cat: 'all' })
}
function goForum(forum: ForumSearchItem) {
  rememberForum({ id: forum.forumId, name: forum.forumName, avatar: forum.avatar })
  navigate({ view: 'bar', forumId: forum.forumId })
  closePopover()
}
function goRecent(forum: { id: number; name: string; avatar: string }) {
  navigate({ view: 'bar', forumId: forum.id })
  closePopover()
}
function goTopic(topic: TopicItem) {
  // 话题没有独立的接口：按话题名搜帖子
  go(topic.topicName)
}
</script>
<template>
  <section class="popover search-panel" data-popover-root role="dialog" :aria-label="t('搜索', 'Search')">
    <div class="input">
      <Icon name="search" :size="18" />
      <input
        ref="input"
        v-model="q"
        :aria-label="t('搜索内容', 'Search query')"
        :placeholder="t('搜索帖子、贴吧或粘贴贴吧链接', 'Search threads or forums, or paste a Tieba link')"
        spellcheck="false"
        @keydown.enter="confirmKey($event, go)"
      />
      <button v-if="q && !manualLink" type="button" :title="t('清空', 'Clear')" @click="clear">
        <Icon name="dismissCircle" :size="16" />
      </button>
      <button
        type="button"
        class="kbd"
        :title="t('关闭搜索', 'Close search')"
        :aria-label="t('关闭搜索', 'Close search')"
        @click="closePopover"
      >
        Esc
      </button>
    </div>
    <div class="scroll results">
      <div v-if="link" class="direct">
        <button type="button" class="direct-open" @click="direct($event)" @auxclick.middle.prevent="direct($event)">
          <span class="meta"
            >{{ manualLink ? t('已粘贴', 'Pasted') : t('来自剪贴板', 'From clipboard') }} ·
            {{ preview?.forum ? forumLabel(preview.forum) : t('百度贴吧', 'Baidu Tieba')
            }}<span v-if="destination"> · {{ destination }}</span></span
          >
          <b>{{
            link.view === 'bar'
              ? forumLabel(link.forumName)
              : preview?.title ||
                (checking ? t('正在获取帖子标题…', 'Loading thread title…') : t('帖子 ', 'Thread ') + link.threadId)
          }}</b>
          <span class="action"
            >{{ link.view === 'bar' ? t('进入贴吧', 'Open forum') : t('直达帖子', 'Go to thread') }}
            <Icon name="forward" :size="14"
          /></span>
        </button>
        <button type="button" class="btn btn-ghost btn-xs" @click="clear">{{ t('取消', 'Cancel') }}</button>
      </div>
      <template v-else-if="!kw">
        <div class="pop-head">
          {{ t('搜索历史', 'Search history') }}
          <button class="btn btn-ghost btn-xs" type="button" @click="clearSearchHistory()">
            {{ t('清空', 'Clear') }}
          </button>
        </div>
        <button v-for="h in searchHistory" :key="h" class="pop-item" type="button" @click="go(h)">
          <Icon name="history" :size="16" class="muted" />
          <span class="grow">{{ h }}</span>
        </button>
        <div v-if="!searchHistory.length" class="empty" style="padding: 18px">
          {{ t('暂无搜索历史', 'No search history') }}
        </div>
        <template v-if="recentForums.length">
          <div class="pop-section">{{ t('常逛的吧', 'Recent forums') }}</div>
          <button v-for="f in recentForums.slice(0, 4)" :key="f.id" class="pop-item" type="button" @click="goRecent(f)">
            <Avatar :src="f.avatar" :name="f.name" :size="18" :radius="4" />
            <span class="grow">{{ f.name }}</span>
          </button>
        </template>
        <template v-if="hotTopics.length">
          <div class="pop-section">{{ t('热议话题', 'Trending topics') }}</div>
          <button
            v-for="(topic, i) in hotTopics"
            :key="topic.topicId"
            class="pop-item"
            type="button"
            @click="goTopic(topic)"
          >
            <span class="rank num">{{ i + 1 }}</span>
            <span class="grow">{{ topic.topicName }}</span>
            <span class="badge" :class="topic.tag === 1 ? 'badge-new' : 'badge-hot'">{{
              topic.tag === 1 ? t('新', 'New') : t('热', 'Hot')
            }}</span>
          </button>
        </template>
      </template>
      <template v-else>
        <button class="pop-item" type="button" @click="go()">
          <Icon name="search" :size="16" class="muted" />
          <span class="grow">{{ t(`搜索“${kw}”`, `Search for “${kw}”`) }}</span>
        </button>
        <template v-if="forumMatches.length">
          <div class="pop-section">{{ t('贴吧', 'Forums') }}</div>
          <button v-for="f in forumMatches" :key="f.forumId" class="pop-item" type="button" @click="goForum(f)">
            <Avatar :src="f.avatar" :name="f.forumNameShow || f.forumName" :size="18" :radius="4" />
            <span class="grow">{{ f.forumNameShow || f.forumName }}</span>
            <span class="muted num">{{ f.postNum }} {{ t('帖', f.postNum === 1 ? 'post' : 'posts') }}</span>
          </button>
        </template>
        <template v-if="suggestions.length">
          <div class="pop-section">{{ t('联想词', 'Suggestions') }}</div>
          <button v-for="s in suggestions.slice(0, 6)" :key="s" class="pop-item" type="button" @click="go(s)">
            <Icon name="search" :size="16" class="muted" />
            <span class="grow">{{ s }}</span>
          </button>
        </template>
      </template>
    </div>
  </section>
</template>
<style scoped>
.search-panel {
  position: fixed;
  top: calc(var(--titlebar-h) + 10px);
  left: 50%;
  right: auto;
  transform: translateX(-50%);
  width: min(540px, calc(100vw - 32px));
  padding: 10px;
}
.search-panel .input {
  height: 40px;
}
.results {
  max-height: min(470px, calc(100vh - var(--titlebar-h) - 100px));
  margin-top: 6px;
}
.direct {
  display: flex;
  align-items: center;
  padding-right: 10px;
  background: var(--accent-soft);
  border-radius: var(--radius-md);
}
.direct-open {
  flex: 1;
  min-width: 0;
  display: grid;
  gap: 6px;
  text-align: left;
  padding: 14px;
  overflow-wrap: anywhere;
}
.direct:hover {
  background: var(--accent-soft-hover);
}
.meta {
  font-size: var(--fs-xs);
  color: var(--text-2);
}
.action {
  font-size: var(--fs-sm);
  color: var(--accent);
  display: flex;
  gap: 5px;
  align-items: center;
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
