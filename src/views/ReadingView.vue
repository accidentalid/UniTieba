<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { t } from '../lib/i18n.ts'
import { commands, type StoredThread, type StoredThreadsPage } from '../bindings'
import ListFilter from '../components/ui/ListFilter.vue'
import { useConfirm } from '../composables/useConfirm.ts'
import Icon from '../components/ui/Icon.vue'
import LoadMore from '../components/ui/LoadMore.vue'
import SegmentedControl from '../components/ui/SegmentedControl.vue'
import { usePaged } from '../composables/usePaged'
import { call } from '../lib/api'
import { forumLabel, timeAgo } from '../lib/format'
import { history, rememberThread, clearHistory, forumOf } from '../stores/library.ts'
import { session } from '../stores/session.ts'
import { settings } from '../stores/settings.ts'
import { openModal, toast } from '../stores/ui.ts'
import { navigate, openThread, threadClick, type Route, type Pane } from '../stores/workspace.ts'

const props = defineProps<{ tabId?: string; route: Route; pane: Pane; reload?: number }>()
const localSection = ref('continue')
const section = computed({
  get: () =>
    props.tabId
      ? props.route.section === 'history' || props.route.section === 'favorites'
        ? props.route.section
        : 'continue'
      : (props.route.section ?? localSection.value),
  set: (value: string) => {
    if (props.tabId) navigate({ view: 'reading', section: value }, { tabId: props.tabId, replace: true })
    else localSection.value = value
  }
})
const filter = ref('')
const query = computed(() => filter.value.trim().toLowerCase())
const visits = useConfirm(async () => {
  clearHistory()
  toast(t('浏览历史已清空', 'History cleared'), { icon: 'delete' })
})
watch([section, () => session.epoch], () => {
  filter.value = ''
  visits.confirming.value = false
})
const sections = [
  { value: 'continue', label: t('继续阅读', 'Continue') },
  { value: 'history', label: t('浏览历史', 'History') },
  { value: 'favorites', label: t('我的收藏', 'Favorites') }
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
watch(
  [favorites, () => session.epoch, () => props.reload],
  ([active]) => {
    if (active || items.value.length || loading.value) void reloadFavorites()
  },
  { immediate: true }
)
const state = computed(() =>
  loading.value || !loaded.value ? 'loading' : error.value ? 'error' : hasMore.value ? 'more' : 'end'
)
interface Row {
  id: number
  title: string
  forum: string
  info: string
  author?: string
  position?: number
  floor?: number
  gone?: boolean
}
const available = computed<Row[]>(() => {
  if (favorites.value)
    return items.value.map((item) => ({
      id: item.threadId,
      title: item.title,
      forum: item.forumName,
      author: item.author?.nameShow || item.author?.name,
      info: item.isDeleted
        ? t('原帖已删除', 'Original thread deleted')
        : item.newPostCount > 0
          ? t(
              `${item.newPostCount} 条新回复`,
              `${item.newPostCount} new ${item.newPostCount === 1 ? 'reply' : 'replies'}`
            )
          : t('已收藏', 'Saved to favorites'),
      position: item.markPid > 0 ? item.markPid : undefined,
      gone: item.isDeleted
    }))
  const list = section.value === 'continue' ? history.value.filter((item) => item.postId) : history.value
  return list.map((item) => ({
    id: item.tid,
    title: item.title,
    forum: item.forumName || (item.forumId ? forumOf(item.forumId)?.name : '') || '',
    info: timeAgo(item.at),
    position: item.postId,
    floor: item.floor
  }))
})
const rows = computed(() =>
  query.value
    ? available.value.filter((row) =>
        [row.title, forumLabel(row.forum), row.author ?? ''].some((s) => s.toLowerCase().includes(query.value))
      )
    : available.value
)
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
          <h1>{{ t('阅读中心', 'Reading') }}</h1>
          <SegmentedControl v-model="section" :options="sections" />
        </header>
        <div v-if="favorites && !session.user" class="empty">
          <Icon name="bookmark" :size="32" /><b>{{ t('登录后查看收藏的帖子', 'Log in to see your favorites.') }}</b>
          <button class="btn btn-primary btn-sm" type="button" @click="openModal('login')">
            {{ t('登录', 'Log in') }}
          </button>
        </div>
        <template v-else>
          <p v-if="settings.incognito && !favorites" class="hint">
            {{
              t(
                '无痕模式已开启，新浏览的帖子和进度不会保存。',
                'Incognito mode is on. New visits and reading progress won’t be saved.'
              )
            }}
          </p>
          <div v-if="available.length || filter" class="reading-tools">
            <ListFilter
              v-model="filter"
              :placeholder="
                favorites
                  ? t('筛选已加载的收藏', 'Filter loaded favorites')
                  : t('搜索标题或吧名', 'Search titles or forums')
              "
            />
            <button
              v-if="section === 'history' && history.length"
              class="btn btn-ghost btn-sm"
              type="button"
              @click="visits.run"
            >
              {{ visits.confirming.value ? t('确认清空历史？', 'Clear all history?') : t('清空历史', 'Clear history') }}
            </button>
          </div>
          <article v-for="row in rows" :key="row.id" class="reading-row">
            <button
              type="button"
              class="read"
              :disabled="row.gone"
              @click="read(row, $event)"
              @auxclick.middle.prevent="read(row, $event)"
            >
              <span class="hint"
                ><template v-if="row.forum">{{ forumLabel(row.forum) }} · </template
                ><template v-if="row.author">{{ row.author }} · </template>{{ row.info }}</span
              >
              <b>{{ row.title || t('无标题帖子', 'Untitled thread') }}</b>
              <span v-if="row.position && !row.gone" class="position">
                <Icon name="book" :size="16" />{{
                  row.floor
                    ? t(`从第 ${row.floor} 楼继续`, `Resume at #${row.floor}`)
                    : t('从收藏位置继续', 'Resume from bookmark')
                }}
              </span>
            </button>
            <button
              v-if="row.position && !row.gone"
              type="button"
              class="btn btn-ghost btn-sm"
              @click="read(row, $event, true)"
            >
              {{ t('从头看', 'Read from start') }}
            </button>
          </article>
          <div v-if="query" class="filter-results">
            <span class="hint">{{
              rows.length
                ? t(`已匹配 ${rows.length} 篇`, `${rows.length} ${rows.length === 1 ? 'match' : 'matches'}`)
                : t('当前列表没有匹配的帖子', 'No matching threads in this list')
            }}</span>
            <button v-if="favorites && hasMore" type="button" class="btn btn-sm" :disabled="loading" @click="loadMore">
              {{ loading ? t('加载中…', 'Loading…') : error ? t('重试', 'Retry') : t('加载更多', 'Load more') }}
            </button>
          </div>
          <LoadMore
            v-else-if="favorites && (rows.length || state !== 'end')"
            :state="state"
            @more="loadMore"
            @retry="loadMore"
          >
            <template #error>{{ error }}</template>
          </LoadMore>
          <div v-else-if="!rows.length" class="empty">
            <Icon :name="favorites ? 'bookmark' : 'book'" :size="32" />
            <b>{{
              favorites
                ? t('还没有收藏帖子', 'No favorites yet')
                : section === 'continue'
                  ? t('还没有阅读进度', 'No saved reading progress yet')
                  : t('还没有浏览记录', 'No browsing history yet')
            }}</b>
            <span v-if="section === 'continue' && !settings.incognito">{{
              t(
                '看帖时向下滚动，下次可以从读到的楼层继续。',
                'Scroll down in a thread to pick up where you left off next time.'
              )
            }}</span>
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
.reading-tools,
.filter-results {
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: var(--space-sm);
  padding-bottom: var(--space-md);
}
.filter-results {
  padding-block: var(--space-lg);
}
@container pane (max-width:460px) {
  header :deep(.seg) {
    max-width: 100%;
    width: 100%;
  }
  header :deep(.seg-btn) {
    flex: 1 0 auto;
    padding-inline: var(--space-xs);
    font-size: var(--fs-xs);
  }
  .reading-tools :deep(.list-filter) {
    flex: 1 1 130px;
  }
  .reading-row {
    flex-wrap: wrap;
  }
  .read b {
    font-size: var(--fs-body);
  }
}
</style>
