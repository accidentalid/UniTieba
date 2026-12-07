<script setup>
import { ref, computed, watch } from 'vue'
import Icon from '../components/ui/Icon.vue'
import SegmentedControl from '../components/ui/SegmentedControl.vue'
import PostCard from '../components/post/PostCard.vue'
import ForumCard from '../components/post/ForumCard.vue'
import { searchThreads, searchForums, content, pushSearchHistory, clearSearchHistory } from '../stores/content.js'
import { navigate, openThread } from '../stores/workspace.js'
import { settings } from '../stores/settings.js'
import { HOT_TOPICS, MOCK_USERS } from '../lib/data.js'

const props = defineProps({ tabId: String, route: Object, pane: String })

const q = ref(props.route.q || '')
const cat = ref(props.route.cat || 'all')
const cats = [
  { value: 'all', label: '全部' },
  { value: 'thread', label: '帖子' },
  { value: 'forum', label: '贴吧' },
  { value: 'user', label: '用户' }
]
const kw = computed(() => (props.route.q || '').trim())
const lower = computed(() => kw.value.toLowerCase())
const results = computed(() => searchThreads(kw.value, cat.value))
const forumRes = computed(() => searchForums(kw.value))
const userRes = computed(() =>
  MOCK_USERS.filter((u) => u.name.toLowerCase().includes(lower.value) || u.bio.includes(kw.value))
)
const showThreads = computed(() => (cat.value === 'all' || cat.value === 'thread') && results.value.length)
const showForums = computed(() => (cat.value === 'all' || cat.value === 'forum') && forumRes.value.length)
const showUsers = computed(() => (cat.value === 'all' || cat.value === 'user') && userRes.value.length)
const empty = computed(
  () => kw.value && cat.value !== 'thread' && !showThreads.value && !showForums.value && !showUsers.value
)

watch(
  () => props.route.q,
  (v) => (q.value = v || '')
)
watch(
  () => props.route.cat,
  (v) => (cat.value = v || 'all')
)
watch(cat, (v) => {
  if (kw.value) navigate({ view: 'search', q: kw.value, cat: v }, { tabId: props.tabId, replace: true })
})

function submit() {
  const s = q.value.trim()
  if (!s) return
  pushSearchHistory(s)
  navigate({ view: 'search', q: s, cat: 'all' }, { tabId: props.tabId })
}
function goH(h) {
  q.value = h
  submit()
}
function goTopic(t) {
  if (t.threadId) openThread(t.threadId)
  else goH(t.query)
}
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
            <button
              v-if="content.searchHistory.length"
              class="btn btn-ghost btn-xs"
              type="button"
              @click="clearSearchHistory()"
            >
              清空
            </button>
          </div>
          <div v-if="content.searchHistory.length" class="sv-chips">
            <button v-for="h in content.searchHistory" :key="h" class="chip" type="button" @click="goH(h)">
              <Icon name="history" :size="14" />{{ h }}
            </button>
          </div>
          <div v-else class="sv-empty">暂无搜索历史</div>

          <div class="sec-head"><h2>大家都在搜</h2></div>
          <ol class="sv-topics">
            <li
              v-for="t in HOT_TOPICS"
              :key="t.rank"
              role="button"
              tabindex="0"
              @click="goTopic(t)"
              @keydown.enter="goTopic(t)"
            >
              <span class="topic-rank num">{{ t.rank }}</span>
              <span class="topic-title">{{ t.title }}</span>
              <span class="badge" :class="'badge-' + t.badgeType">{{ t.badge }}</span>
              <span class="topic-heat num">{{ t.heat }}</span>
            </li>
          </ol>
        </template>

        <template v-else>
          <div class="sticky-bar">
            <SegmentedControl v-model="cat" :options="cats" />
            <span class="spacer" />
            <span class="muted num">{{ results.length }} 帖子 · {{ forumRes.length }} 贴吧</span>
          </div>

          <template v-if="showForums">
            <div class="sec-head"><h2>贴吧</h2></div>
            <div class="fgrid sv-fgrid">
              <ForumCard v-for="f in forumRes" :key="f.id" :forum="f" />
            </div>
          </template>
          <template v-if="showThreads">
            <div class="sec-head"><h2>帖子</h2></div>
            <PostCard v-for="t in results" :key="t.id" :thread="t" :layout="settings.feedStyle" />
          </template>
          <template v-if="showUsers">
            <div class="sec-head"><h2>用户</h2></div>
            <div class="users">
              <div v-for="u in userRes" :key="u.id" class="user">
                <img class="avatar" :src="u.avatar" alt="" style="width: 40px; height: 40px" />
                <div class="grow">
                  <b>{{ u.name }}</b>
                  <div class="muted">{{ u.id }} · 粉丝 {{ u.fans }}</div>
                  <div class="bio">{{ u.bio }}</div>
                </div>
                <button class="btn btn-sm" type="button">关注</button>
              </div>
            </div>
          </template>
          <div v-if="empty" class="empty"><Icon name="search" :size="32" />没有找到与“{{ kw }}”相关的内容</div>
        </template>
      </div>
    </div>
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
.sv-fgrid {
  grid-template-columns: repeat(auto-fill, minmax(240px, 1fr));
}
.muted {
  font-size: var(--fs-xs);
  color: var(--text-3);
}
.users {
  display: flex;
  flex-direction: column;
}
.user {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 12px 0;
  border-bottom: 1px solid var(--stroke);
}
.grow {
  flex: 1;
  min-width: 0;
}
.user b {
  font-size: var(--fs-sm);
}
.bio {
  font-size: var(--fs-xs);
  color: var(--text-2);
  margin-top: 2px;
}
</style>
