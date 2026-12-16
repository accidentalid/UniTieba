<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { commands, type StoredThread, type StoredThreadsPage } from '../bindings'
import Icon from '../components/ui/Icon.vue'
import LoadMore from '../components/ui/LoadMore.vue'
import SegmentedControl from '../components/ui/SegmentedControl.vue'
import { usePaged } from '../composables/usePaged'
import { call } from '../lib/api'
import { timeAgo } from '../lib/format'
import { history, rememberThread } from '../stores/library.ts'
import { session } from '../stores/session.ts'
import { settings } from '../stores/settings.ts'
import { openModal } from '../stores/ui.ts'
import { openThread, threadClick, type Route, type Pane } from '../stores/workspace.ts'

const props = defineProps<{ tabId?: string; route: Route; pane: Pane; reload?: number }>()
const section = ref('continue')
const sections = [
  { value: 'continue', label: '继续阅读' },
  { value: 'history', label: '浏览历史' },
  { value: 'favorites', label: '我的收藏' }
]
const favorites = computed(() => section.value === 'favorites')
const size = 20
const {
  items,
  loading,
  error,
  hasMore,
  loaded,
  reload: reloadFavorites,
  loadMore
} = usePaged<StoredThreadsPage, StoredThread, number>({
  head: () => 0,
  fetch: async (offset) =>
    favorites.value && session.user ? call(commands.getStoredThreads(offset, size)) : { items: [] },
  next: (page, offset) => (page.items.length < size ? null : offset + size),
  items: (page) => page.items,
  key: (item) => item.threadId
})
watch([favorites, () => session.epoch, () => props.reload], ([active]) => {
  if (active || items.value.length || loading.value) void reloadFavorites()
})
const state = computed(() =>
  loading.value || !loaded.value ? 'loading' : error.value ? 'error' : hasMore.value ? 'more' : 'end'
)
interface Row {
  id: number
  title: string
  forum: string
  info: string
  position?: number
  floor?: number
  gone?: boolean
}
const rows = computed<Row[]>(() => {
  if (favorites.value)
    return items.value.map((item) => ({
      id: item.threadId,
      title: item.title,
      forum: item.forumName,
      info: item.isDeleted ? '原帖已删除' : item.newPostCount > 0 ? item.newPostCount + ' 条新回复' : '已收藏',
      position: item.markPid > 0 ? item.markPid : undefined,
      gone: item.isDeleted
    }))
  const list = section.value === 'continue' ? history.value.filter((item) => item.postId) : history.value
  return list.map((item) => ({
    id: item.tid,
    title: item.title,
    forum: item.forumName,
    info: timeAgo(item.at),
    position: item.postId,
    floor: item.floor
  }))
})
function read(row: Row, event: MouseEvent, fromStart = false) {
  if (row.gone) return
  rememberThread(row.id, row.title)
  openThread(row.id, { ...threadClick(event), pane: props.pane, postId: fromStart ? undefined : row.position })
}
</script>
<template>
  <div class="page">
    <div class="page-duo">
      <section class="page-col reading">
        <header>
          <h1>阅读中心</h1>
          <SegmentedControl v-model="section" :options="sections" />
        </header>
        <div v-if="favorites && !session.user" class="empty">
          <Icon name="bookmark" :size="32" /><b>登录后查看收藏的帖子</b>
          <button class="btn btn-primary btn-sm" type="button" @click="openModal('login')">登录</button>
        </div>
        <template v-else>
          <p v-if="settings.incognito && !favorites" class="hint">无痕模式已开启，新浏览的帖子和进度不会保存。</p>
          <article v-for="row in rows" :key="row.id" class="reading-row">
            <button
              type="button"
              class="read"
              :disabled="row.gone"
              @click="read(row, $event)"
              @auxclick.middle.prevent="read(row, $event)"
            >
              <span class="hint">{{ row.forum ? row.forum + '吧' : '贴吧' }} · {{ row.info }}</span>
              <b>{{ row.title || '无标题帖子' }}</b>
              <span v-if="row.position && !row.gone" class="position">
                <Icon name="book" :size="16" />{{ row.floor ? '从第 ' + row.floor + ' 楼继续' : '从收藏位置继续' }}
              </span>
            </button>
            <button
              v-if="row.position && !row.gone"
              type="button"
              class="btn btn-ghost btn-sm"
              @click="read(row, $event, true)"
            >
              从头看
            </button>
          </article>
          <LoadMore
            v-if="favorites && (rows.length || state !== 'end')"
            :state="state"
            @more="loadMore"
            @retry="loadMore"
          >
            <template #error>{{ error }}</template>
          </LoadMore>
          <div v-else-if="!rows.length" class="empty">
            <Icon :name="favorites ? 'bookmark' : 'book'" :size="32" />
            <b>{{ favorites ? '还没有收藏帖子' : section === 'continue' ? '还没有阅读进度' : '还没有浏览记录' }}</b>
            <span v-if="section === 'continue' && !settings.incognito">看帖时向下滚动，下次可以从读到的楼层继续。</span>
          </div>
        </template>
      </section>
    </div>
  </div>
</template>
<style scoped>
header {
  display: flex;
  gap: 14px;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  padding: 4px 0 18px;
}
h1 {
  font-size: var(--fs-2xl);
}
.reading-row {
  display: flex;
  align-items: center;
  gap: 8px;
  border-top: 1px solid var(--stroke);
  padding: 2px 0;
}
.read {
  display: grid;
  gap: 6px;
  flex: 1;
  min-width: 0;
  text-align: left;
  padding: 15px 0;
  overflow-wrap: anywhere;
}
.read b {
  font-size: var(--fs-lg);
  font-weight: 600;
}
.read:enabled:hover b,
.position {
  color: var(--accent);
}
.position {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: var(--fs-sm);
}
.hint {
  font-size: var(--fs-sm);
  color: var(--text-3);
}
p.hint {
  margin-bottom: 14px;
}
.empty {
  padding: 72px 12px;
}
</style>
