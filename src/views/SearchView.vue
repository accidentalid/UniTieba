<script setup lang="ts">
/* 搜索页：帖子（分页 + 排序）、贴吧、用户。贴吧和用户是一次性返回的精确 + 模糊结果。 */
import { computed, onMounted, ref, shallowRef, watch, type PropType } from 'vue'
import Icon from '../components/ui/Icon.vue'
import Avatar from '../components/ui/Avatar.vue'
import BackToTop from '../components/ui/BackToTop.vue'
import SegmentedControl from '../components/ui/SegmentedControl.vue'
import ThreadCard from '../components/post/ThreadCard.vue'
import BlockedThreads from '../components/post/BlockedThreads.vue'
import LoadMore from '../components/ui/LoadMore.vue'
import { call, errorMessage } from '../lib/api'
import {
  commands,
  type ForumSearchItem,
  type SearchPage,
  type SearchSort,
  type ThreadSearchItem,
  type UserSearchItem
} from '../bindings'
import { cardFromSearch, type ThreadCard as ThreadCardModel } from '../lib/models'
import { avatarUrl, formatCount } from '../lib/format'
import { usePaged } from '../composables/usePaged'
import { pushSearchHistory, rememberForum, searchHistory } from '../stores/library'
import { loadTopics, topics } from '../stores/explore'
import { tiebaLinkFromText } from '../lib/external'
import { navigate, openThread, openUser, type Pane, type Route } from '../stores/workspace.ts'
import { isThreadBlocked, settings } from '../stores/settings.ts'

type Cat = 'all' | 'thread' | 'forum' | 'user'
const cats = [
  { value: 'all', label: '全部' },
  { value: 'thread', label: '帖子' },
  { value: 'forum', label: '贴吧' },
  { value: 'user', label: '用户' }
]
const sorts = [
  { value: 'relevant', label: '相关' },
  { value: 'newest', label: '最新' },
  { value: 'oldest', label: '最早' }
]
const PAGE_SIZE = 20

const props = defineProps({
  tabId: String,
  route: { type: Object as PropType<Route>, required: true },
  pane: String as PropType<Pane>,
  reload: Number
})

const q = ref(props.route.q ?? '')
const sort = ref<SearchSort>('relevant')

const kw = computed(() => (props.route.q ?? '').trim())
const cat = computed<Cat>(() => {
  const value = props.route.cat
  return value === 'thread' || value === 'forum' || value === 'user' ? value : 'all'
})
const catModel = computed({
  get: () => cat.value,
  set: (value: string) => navigate({ view: 'search', q: kw.value, cat: value }, { tabId: props.tabId, replace: true })
})

const showThreads = computed(() => cat.value === 'all' || cat.value === 'thread')
const showForums = computed(() => (cat.value === 'all' || cat.value === 'forum') && forums.value.length > 0)
const showUsers = computed(() => (cat.value === 'all' || cat.value === 'user') && users.value.length > 0)

watch(
  () => props.route.q,
  (value) => (q.value = value ?? '')
)
onMounted(() => loadTopics().catch(() => undefined))

function submit() {
  const s = q.value.trim()
  if (!s) return
  const link = tiebaLinkFromText(s)
  if (link) {
    q.value = kw.value
    if (link.view === 'thread') openThread(link.threadId, link)
    else navigate(link, { tabId: props.tabId })
    return
  }
  pushSearchHistory(s)
  navigate({ view: 'search', q: s, cat: 'all' }, { tabId: props.tabId })
}
function goHistory(word: string) {
  pushSearchHistory(word)
  navigate({ view: 'search', q: word, cat: 'all' }, { tabId: props.tabId })
}

/* ---------- 贴吧 / 用户 ---------- */
const forums = shallowRef<ForumSearchItem[]>([])
const users = shallowRef<UserSearchItem[]>([])
const sideError = ref('')

async function loadSide(): Promise<void> {
  forums.value = []
  users.value = []
  try {
    const [forumResult, userResult] = await Promise.all([
      call(commands.searchForums(kw.value)),
      call(commands.searchUsers(kw.value))
    ])
    // 精确匹配排在最前，后面跟模糊结果
    forums.value = [forumResult.exact, ...forumResult.fuzzy].filter((item): item is ForumSearchItem => item !== null)
    users.value = [userResult.exact, ...userResult.fuzzy].filter((item): item is UserSearchItem => item !== null)
  } catch (err) {
    sideError.value = errorMessage(err)
  }
}

function goForum(forum: ForumSearchItem) {
  rememberForum({ id: forum.forumId, name: forum.forumName, avatar: forum.avatar })
  navigate({ view: 'bar', forumId: forum.forumId })
}

function goUser(user: UserSearchItem) {
  openUser(user.id, user.nickName || user.name, user.portrait)
}

/* ---------- 帖子 ---------- */
/** 同一个帖子可能命中多层：每个帖子只留第一条命中，记下它的 pid 用来定位。 */
const hitPid = new Map<number, number>()

const {
  items: hits,
  loading,
  error,
  hasMore,
  loaded,
  loadMore,
  reload: reloadList
} = usePaged<SearchPage<ThreadSearchItem>, ThreadCardModel, number>({
  head: () => 1,
  fetch: (page) => call(commands.searchThreads(kw.value, page, PAGE_SIZE, sort.value)),
  next: (page, cursor) => (page.hasMore ? cursor + 1 : null),
  items: (page) => {
    const out: ThreadCardModel[] = []
    for (const hit of page.items) {
      if (out.some((card) => card.id === hit.tid)) continue
      if (hit.pid && !hitPid.has(hit.tid)) hitPid.set(hit.tid, hit.pid)
      out.push(cardFromSearch(hit))
    }
    return out
  },
  key: (card) => card.id
})

const visibleHits = computed(() => hits.value.filter((card) => !isThreadBlocked(card.title, card.summary)))

const state = computed(() => {
  if (loading.value || !loaded.value) return 'loading'
  if (error.value) return 'error'
  return hasMore.value ? 'more' : 'end'
})
const empty = computed(() => kw.value && loaded.value && !hits.value.length && !showForums.value && !showUsers.value)

async function reset(): Promise<void> {
  hitPid.clear()
  await Promise.all([reloadList(), loadSide()])
}

onMounted(() => void reset())
watch(
  () => props.reload,
  () => void reset()
)
// 排序变了从头再搜
watch(sort, () => {
  hitPid.clear()
  void reloadList()
})

const hotTopics = computed(() => topics.value.slice(0, 10))
</script>

<template>
  <div class="page">
    <div class="page-duo">
      <div class="page-col">
        <div class="pv-head">
          <div>
            <h1>搜索</h1>
            <p class="pv-sub">帖子标题、正文、贴吧与用户</p>
          </div>
        </div>
        <form class="input sv-input" @submit.prevent="submit">
          <Icon name="search" :size="16" />
          <input v-model="q" placeholder="输入关键词，回车搜索" spellcheck="false" />
          <button v-if="q" class="sv-clear" type="button" title="清空" @click="q = ''">
            <Icon name="dismissCircle" :size="16" />
          </button>
          <button class="btn btn-primary btn-sm" type="submit">搜索</button>
        </form>

        <template v-if="!kw">
          <div class="sec-head">
            <h2>搜索历史</h2>
          </div>
          <div v-if="searchHistory.length" class="sv-chips">
            <button v-for="h in searchHistory" :key="h" class="chip" type="button" @click="goHistory(h)">
              <Icon name="history" :size="14" />{{ h }}
            </button>
          </div>
          <div v-else class="sv-empty">暂无搜索历史</div>

          <div class="sec-head"><h2>大家都在搜</h2></div>
          <ol class="sv-topics">
            <li
              v-for="(t, i) in hotTopics"
              :key="t.topicId"
              role="button"
              tabindex="0"
              @click="goHistory(t.topicName)"
              @keydown.enter="goHistory(t.topicName)"
            >
              <span class="topic-rank num">{{ i + 1 }}</span>
              <span class="topic-title">{{ t.topicName }}</span>
              <span class="badge" :class="t.tag === 1 ? 'badge-new' : 'badge-hot'">{{
                t.tag === 1 ? '新' : '热'
              }}</span>
              <span class="topic-heat num">{{ formatCount(t.discussNum) }} 讨论</span>
            </li>
          </ol>
        </template>

        <template v-else>
          <div class="sticky-bar">
            <SegmentedControl v-model="catModel" :options="cats" />
            <span class="spacer" />
            <SegmentedControl v-if="showThreads" v-model="sort" :options="sorts" />
          </div>

          <template v-if="showForums">
            <div class="sec-head"><h2>贴吧</h2></div>
            <button v-for="f in forums" :key="f.forumId" class="sv-forum" type="button" @click="goForum(f)">
              <Avatar :src="f.avatar" :name="f.forumNameShow || f.forumName" :size="44" :radius="12" />
              <span class="grow">
                <b>{{ f.forumNameShow || f.forumName }}</b>
                <span class="muted num">{{ formatCount(f.postNum) }} 帖子 · {{ formatCount(f.concernNum) }} 关注</span>
                <span v-if="f.slogan || f.intro" class="sv-forum-intro">{{ f.slogan || f.intro }}</span>
              </span>
              <Icon name="chevronRight" :size="16" />
            </button>
          </template>

          <template v-if="showUsers">
            <div class="sec-head"><h2>用户</h2></div>
            <button v-for="u in users" :key="u.id" class="sv-user" type="button" @click="goUser(u)">
              <Avatar :src="avatarUrl(u.portrait)" :name="u.nickName || u.name" :size="40" :radius="20" />
              <span class="grow">
                <b>{{ u.nickName || u.name }}</b>
                <span v-if="u.intro" class="sv-user-intro">{{ u.intro }}</span>
                <span class="muted num">粉丝 {{ formatCount(u.fansNum) }}</span>
              </span>
            </button>
          </template>

          <template v-if="showThreads">
            <div v-if="visibleHits.length" class="sec-head">
              <h2>帖子</h2>
            </div>
            <ThreadCard
              v-for="card in visibleHits"
              :key="card.id"
              :card="card"
              :post-id="hitPid.get(card.id)"
              :layout="settings.feedStyle"
            />
          </template>

          <div v-if="sideError" class="empty sv-note">
            <Icon name="info" :size="24" />
            <span>贴吧 / 用户没搜出来：{{ sideError }}</span>
            <button class="btn btn-ghost btn-xs" type="button" @click="loadSide">重试</button>
          </div>
          <BlockedThreads
            v-if="showThreads && hits.length && !visibleHits.length && !error && !loading"
            :count="hits.length"
            :has-more="hasMore"
            @more="loadMore"
          />
          <LoadMore v-else-if="showThreads && hits.length" :state="state" @more="loadMore" @retry="loadMore">
            <template #error>{{ error }}</template>
          </LoadMore>
          <div v-else-if="showThreads && state === 'loading' && !showForums && !showUsers" class="empty sv-note">
            <span class="spinner"></span>搜索中…
          </div>
          <div v-else-if="showThreads && state === 'error' && !hits.length" class="empty sv-note">
            <Icon name="info" :size="24" />
            <span>{{ error }}</span>
            <button class="btn btn-ghost btn-xs" type="button" @click="loadMore">重试</button>
          </div>
          <div v-else-if="empty" class="empty sv-note">
            <Icon name="search" :size="32" />没有找到与“{{ kw }}”相关的内容
          </div>
        </template>
      </div>
    </div>
    <BackToTop />
  </div>
</template>

<style scoped>
.sv-input {
  height: 38px;
  border-radius: var(--radius-md);
  background: var(--bg-sunken);
  box-shadow: none;
  padding-right: 6px;
}
.sv-input:focus-within {
  background: var(--bg-input);
  box-shadow:
    inset 0 0 0 1px var(--accent),
    0 0 0 3px var(--accent-ring);
}
.sv-input input {
  font-size: var(--fs-md);
}
.sv-clear {
  width: 22px;
  height: 22px;
  border-radius: 50%;
  display: grid;
  place-items: center;
  color: var(--text-3);
}
.sv-clear:hover {
  background: var(--bg-subtle-hover);
  color: var(--text-1);
}
.sv-chips {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}
.sv-empty {
  color: var(--text-3);
  font-size: var(--fs-sm);
  padding: 8px 0;
}
.sv-topics {
  list-style: none;
  margin: 0;
  padding: 0;
}
.sv-topics li {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px 0;
  border-bottom: 1px solid var(--stroke);
  cursor: pointer;
}
.sv-topics li:last-child {
  border-bottom: 0;
}
.sv-topics li:hover .topic-title {
  color: var(--accent);
}
.sv-note {
  padding: 40px 24px;
  gap: 10px;
  font-size: var(--fs-sm);
}
.sv-forum,
.sv-user {
  display: flex;
  align-items: center;
  gap: 12px;
  width: 100%;
  padding: 12px 4px;
  text-align: left;
  border-bottom: 1px solid var(--stroke);
  font-size: var(--fs-sm);
}
.sv-forum:hover b,
.sv-user:hover b {
  color: var(--accent);
}
.grow {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 2px;
}
.sv-forum-intro,
.sv-user-intro {
  font-size: var(--fs-xs);
  color: var(--text-2);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.muted {
  font-size: var(--fs-xs);
  color: var(--text-3);
}
</style>
