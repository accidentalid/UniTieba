<script setup lang="ts">
/* 通知浮层：回复我的 / @我的 / 收到的赞。三类各自分页，切到哪类才拉哪类。
   接口不下发已读状态，所以没有未读标记。 */
import { computed, ref, watch } from 'vue'
import Icon from '../ui/Icon.vue'
import SegmentedControl from '../ui/SegmentedControl.vue'
import { call } from '../../lib/api'
import { commands, type AgreeItem, type AtItem, type ReplyItem } from '../../bindings'
import { avatarUrl, timeAgo } from '../../lib/format'
import { usePaged } from '../../composables/usePaged'
import { openThread, navTo, threadClick } from '../../stores/workspace.ts'
import { closePopover, openModal } from '../../stores/ui'
import { session } from '../../stores/session'
import { rememberThread } from '../../stores/library'

type Cat = 'replies' | 'mentions' | 'likes'

/** 三类通知统一成一种行。 */
interface Row {
  key: string
  avatar: string
  author: string
  time: number
  text: string
  /** 被回复 / 被赞的那条内容（给用户看的上下文）。 */
  quote: string
  threadId: number
  threadTitle: string
  postId?: number
  commentId?: number
}

interface Rows {
  rows: Row[]
  hasMore: boolean
  /** 下一页的游标（「收到的赞」用上一页末条的 id）。 */
  cursor: number
}

const name = (user: { nickName: string; name: string }): string => user.nickName || user.name

function replyRow(item: ReplyItem): Row {
  return {
    key: `r${item.postId}`,
    avatar: avatarUrl(item.user.portrait),
    author: name(item.user),
    time: item.createTime,
    text: item.text,
    quote: item.quotePost?.text ?? item.quoteThread?.text ?? '',
    threadId: item.threadId,
    threadTitle: `${item.forumName}吧`,
    ...(item.isFloor ? { commentId: item.postId } : { postId: item.postId })
  }
}

function atRow(item: AtItem): Row {
  return {
    key: `a${item.postId}`,
    avatar: avatarUrl(item.user.portrait),
    author: name(item.user),
    time: item.createTime,
    text: item.text,
    quote: item.quotePost?.text ?? item.quoteThread?.text ?? '',
    threadId: item.thread.threadId,
    threadTitle: item.thread.title,
    // @我：1 主题 / 2 楼层 / 3 楼中楼，与收到的赞不同。
    ...(item.kind === 3 ? { commentId: item.postId } : item.kind === 1 ? {} : { postId: item.postId })
  }
}

function agreeRow(item: AgreeItem): Row {
  // kind：1 主题帖里的楼层 / 2 楼中楼回复 / 3 主题帖（首楼）
  const what = item.kind === 2 ? '赞了你的楼中楼回复' : item.kind === 3 ? '赞了你的帖子' : '赞了你的回复'
  return {
    key: `l${item.id}`,
    avatar: avatarUrl(item.user.portrait),
    author: name(item.user),
    time: item.createTime,
    text: what,
    quote: item.post?.text ?? '',
    threadId: item.thread.threadId,
    threadTitle: item.thread.title,
    ...(item.kind === 2 ? { commentId: item.post?.postId } : item.kind === 3 ? {} : { postId: item.post?.postId })
  }
}

const replies = usePaged<Rows, Row, number>({
  head: () => 1,
  fetch: async (page) => {
    const data = await call(commands.getReplys(page))
    return { hasMore: data.hasMore, cursor: page + 1, rows: data.items.map(replyRow) }
  },
  next: (page) => (page.hasMore ? page.cursor : null),
  items: (page) => page.rows,
  key: (row) => row.key
})

const mentions = usePaged<Rows, Row, number>({
  head: () => 1,
  fetch: async (page) => {
    const data = await call(commands.getAts(page))
    return { hasMore: data.hasMore, cursor: page + 1, rows: data.items.map(atRow) }
  },
  next: (page) => (page.hasMore ? page.cursor : null),
  items: (page) => page.rows,
  key: (row) => row.key
})

const likes = usePaged<Rows, Row, number>({
  head: () => 0,
  fetch: async (lastId) => {
    const data = await call(commands.getAgrees(lastId, 20))
    const last = data.items[data.items.length - 1]
    return { hasMore: data.hasMore, cursor: last ? last.id : 0, rows: data.items.map(agreeRow) }
  },
  next: (page) => (page.hasMore ? page.cursor : null),
  items: (page) => page.rows,
  key: (row) => row.key
})

const lists = { replies, mentions, likes }

const cat = ref<Cat>('replies')
const cats = [
  { value: 'replies', label: '回复' },
  { value: 'mentions', label: '@我' },
  { value: 'likes', label: '赞' }
]

const active = computed(() => {
  const list = lists[cat.value]
  const rows = list.items.value
  return {
    rows,
    loading: list.loading.value || !list.loaded.value,
    error: list.error.value,
    hasMore: list.hasMore.value
  }
})

// 切到哪类才拉哪类；拉过一次就留着
watch(
  cat,
  () => {
    const list = lists[cat.value]
    if (!list.loaded.value) void list.reload()
  },
  { immediate: true }
)

function open(row: Row, event: MouseEvent): void {
  closePopover()
  rememberThread(row.threadId, row.threadTitle)
  openThread(row.threadId, {
    ...threadClick(event),
    postId: row.postId || undefined,
    commentId: row.commentId || undefined
  })
}

function goProfile() {
  closePopover()
  navTo('profile')
}
function openAccount() {
  openModal('account')
  closePopover()
}
</script>

<template>
  <div class="popover notif-pop" style="width: 380px">
    <div class="pop-head">
      <span>通知</span>
    </div>
    <div style="padding: 2px 6px 6px">
      <SegmentedControl v-model="cat" :options="cats" style="width: 100%" />
    </div>
    <div class="scroll" style="max-height: 420px; padding: 2px">
      <button
        v-for="row in active.rows"
        :key="row.key"
        class="notif"
        type="button"
        @click="open(row, $event)"
        @auxclick.middle.prevent="open(row, $event)"
      >
        <img class="avatar" :src="row.avatar" alt="" style="width: 36px; height: 36px" />
        <span class="notif-body">
          <span class="notif-top"
            ><b>{{ row.author }}</b
            ><span class="notif-time">{{ timeAgo(row.time) }}</span></span
          >
          <span class="notif-text">{{ row.text }}</span>
          <span class="notif-thread">{{ row.quote || row.threadTitle }}</span>
        </span>
      </button>
      <div v-if="active.loading" class="empty" style="padding: 28px"><span class="spinner"></span>加载中…</div>
      <div v-else-if="active.error" class="empty" style="padding: 28px">
        <Icon name="info" :size="28" />{{ active.error }}
        <button class="btn btn-ghost btn-xs" type="button" @click="lists[cat].loadMore()">重试</button>
      </div>
      <div v-else-if="!active.rows.length" class="empty" style="padding: 28px">
        <Icon name="bellOff" :size="28" />暂无通知
      </div>
      <button
        v-else-if="active.hasMore"
        class="btn btn-ghost btn-xs notif-more"
        type="button"
        @click="lists[cat].loadMore()"
      >
        加载更多
      </button>
    </div>
    <div class="pop-actions">
      <button class="btn btn-sm" type="button" @click="goProfile"><Icon name="navProfile" :size="16" />个人中心</button>
      <button class="btn btn-sm" type="button" @click="openAccount"><Icon name="user" :size="16" />账号</button>
      <span class="spacer" />
      <img
        v-if="session.user"
        :src="avatarUrl(session.user.portrait)"
        alt=""
        style="width: 24px; height: 24px; border-radius: 50%"
      />
    </div>
  </div>
</template>

<style scoped>
.notif-pop :deep(.seg) {
  display: flex;
  width: 100%;
}
.notif-pop :deep(.seg-btn) {
  flex: 1;
}
.notif {
  display: flex;
  gap: 10px;
  width: 100%;
  padding: 10px;
  border-radius: var(--radius-sm);
  text-align: left;
  align-items: flex-start;
  position: relative;
}
.notif:hover {
  background: var(--bg-subtle-hover);
}
.notif-body {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 3px;
}
.notif-top {
  display: flex;
  justify-content: space-between;
  font-size: var(--fs-sm);
  color: var(--text-1);
}
.notif-time {
  color: var(--text-3);
  font-size: var(--fs-xs);
}
.notif-text {
  font-size: var(--fs-sm);
  color: var(--text-2);
  line-height: 1.5;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}
.notif-thread {
  font-size: var(--fs-xs);
  color: var(--text-3);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.notif-more {
  width: 100%;
  margin: 6px 0;
}
.spacer {
  flex: 1;
}
</style>
