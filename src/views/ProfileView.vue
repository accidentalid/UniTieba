<script setup>
import { computed } from 'vue'
import { ref } from 'vue'
import Icon from '../components/ui/Icon.vue'
import SegmentedControl from '../components/ui/SegmentedControl.vue'
import { navigate, openThread } from '../stores/workspace.js'
import {
  content,
  favorites,
  archives,
  thread,
  forum,
  clearHistory,
  toggleArchive,
  removeCollection
} from '../stores/content.js'
import { settings } from '../stores/settings.js'
import { openModal, toast } from '../stores/ui'
import { CURRENT_USER } from '../lib/data.js'

const props = defineProps({ tabId: String, route: Object, pane: String })

const tabs = [
  { value: 'posts', label: '回复' },
  { value: 'favorites', label: '收藏' },
  { value: 'history', label: '浏览历史' },
  { value: 'archives', label: '归档' },
  { value: 'collections', label: '集锦' }
]
const tab = computed({
  get: () => props.route.tab || 'posts',
  set: (v) => navigate({ view: 'profile', tab: v }, { tabId: props.tabId, replace: true })
})

const myReplies = computed(() =>
  Object.entries(content.threads)
    .flatMap(([id, s]) => s.userReplies.map((r) => ({ ...r, thread: thread(id) })))
    .filter((r) => r.thread)
)
const historyList = computed(() =>
  content.historyRecords.map((h) => ({ ...h, thread: thread(h.threadId) })).filter((h) => h.thread)
)
const cols = computed(() =>
  content.collections.map((c) => {
    const t = c.threadId ? thread(c.threadId) : null
    return { ...c, thread: t, cover: t ? forum(t.forumId)?.avatar : null }
  })
)
const stats = [
  { k: '关注', v: 128 },
  { k: '粉丝', v: 214 },
  { k: '贴子', v: CURRENT_USER.posts },
  { k: '获赞', v: CURRENT_USER.likes }
]
const fmt = (ts) => {
  const d = new Date(ts)
  const p = (n) => String(n).padStart(2, '0')
  return `${d.getMonth() + 1}/${d.getDate()} ${p(d.getHours())}:${p(d.getMinutes())}`
}
</script>

<template>
  <div class="page">
    <div class="page-duo">
      <div class="page-col">
        <header class="pf">
          <img class="avatar" :src="CURRENT_USER.avatar" alt="" style="width: 76px; height: 76px" />
          <div class="grow">
            <div class="pf-name">
              <h1>{{ CURRENT_USER.name }}</h1>
              <span class="pf-id">{{ CURRENT_USER.id }}</span>
            </div>
            <p class="pf-bio">{{ CURRENT_USER.bio }}</p>
            <div class="pf-stats">
              <span v-for="s in stats" :key="s.k"
                ><b class="num">{{ s.v }}</b
                >{{ s.k }}</span
              >
              <span class="pf-meta">贴吧龄 {{ CURRENT_USER.age }} · {{ CURRENT_USER.ip }}</span>
            </div>
          </div>
          <div class="pf-cta">
            <button class="btn" type="button" @click="toast('资料编辑（原型）', { icon: 'edit' })">
              <Icon name="edit" :size="15" />编辑资料
            </button>
            <button class="btn" type="button" @click="openModal('account')">
              <Icon name="user" :size="15" />切换账号
            </button>
          </div>
        </header>

        <div class="sticky-bar pf-tabs">
          <SegmentedControl v-model="tab" :options="tabs" />
          <span class="spacer" />
          <button
            v-if="tab === 'history' && historyList.length"
            class="btn btn-ghost btn-xs"
            type="button"
            @click="clearHistory()"
          >
            清空历史
          </button>
        </div>

        <!-- 回复 -->
        <template v-if="tab === 'posts'">
          <div v-if="!myReplies.length" class="empty">
            <Icon name="comment" :size="32" />你还没有回复过，去首页逛逛吧
          </div>
          <article v-for="r in myReplies" :key="r.id" class="row" @click="openThread(r.thread.id)">
            <img :src="forum(r.thread.forumId)?.avatar" alt="" class="row-avatar" />
            <div class="grow">
              <div class="row-title">{{ r.thread.title }}</div>
              <div class="row-sub">
                {{ r.time }} · 回复 #{{ r.floorNo }}<template v-if="r.replyTo"> @{{ r.replyTo }}</template>
              </div>
              <div class="row-text">{{ r.text }}</div>
            </div>
            <Icon name="chevronRight" :size="16" class="row-chev" />
          </article>
        </template>

        <!-- 收藏 -->
        <template v-else-if="tab === 'favorites'">
          <div v-if="!favorites.length" class="empty"><Icon name="favorite" :size="32" />还没有收藏帖子</div>
          <article v-for="f in favorites" :key="f.thread.id" class="row" @click="openThread(f.thread.id)">
            <img :src="forum(f.thread.forumId)?.avatar" alt="" class="row-avatar" />
            <div class="grow">
              <div class="row-title">{{ f.thread.title }}</div>
              <div class="row-sub">
                {{ forum(f.thread.forumId)?.displayName }} · 收藏于 {{ f.savedAt }} · {{ f.thread.replyCount }} 回复
              </div>
            </div>
            <Icon name="chevronRight" :size="16" class="row-chev" />
          </article>
        </template>

        <!-- 历史 -->
        <template v-else-if="tab === 'history'">
          <div v-if="!historyList.length" class="empty">
            <Icon name="history" :size="32" />{{ settings.incognito ? '无痕模式下不记录浏览历史' : '暂无浏览历史' }}
          </div>
          <article v-for="h in historyList" :key="h.threadId" class="row" @click="openThread(h.threadId)">
            <img :src="forum(h.thread.forumId)?.avatar" alt="" class="row-avatar" />
            <div class="grow">
              <div class="row-title">{{ h.thread.title }}</div>
              <div class="row-sub">{{ forum(h.thread.forumId)?.displayName }} · 浏览于 {{ fmt(h.at) }}</div>
            </div>
            <Icon name="chevronRight" :size="16" class="row-chev" />
          </article>
        </template>

        <!-- 归档 -->
        <template v-else-if="tab === 'archives'">
          <div v-if="!archives.length" class="empty">
            <Icon name="archive" :size="32" />还没有离线归档，在帖子里点「归档」即可断网可读
          </div>
          <article v-for="a in archives" :key="a.thread.id" class="row" @click="openThread(a.thread.id)">
            <img :src="forum(a.thread.forumId)?.avatar" alt="" class="row-avatar" />
            <div class="grow">
              <div class="row-title">{{ a.thread.title }}</div>
              <div class="row-sub">归档于 {{ a.archivedAt }} · {{ a.size }}</div>
            </div>
            <button class="btn btn-xs" type="button" @click.stop="toggleArchive(a.thread.id)">删除</button>
          </article>
        </template>

        <!-- 集锦 -->
        <template v-else>
          <div v-if="!cols.length" class="empty"><Icon name="collections" :size="32" />还没有集锦</div>
          <div class="cols">
            <div
              v-for="c in cols"
              :key="c.id"
              class="col"
              role="button"
              tabindex="0"
              @click="c.thread && openThread(c.thread.id)"
              @keydown.enter="c.thread && openThread(c.thread.id)"
            >
              <img v-if="c.cover" :src="c.cover" alt="" class="col-cover" />
              <div v-else class="col-cover ph"><Icon name="collections" :size="20" /></div>
              <div class="grow">
                <div class="row-title">{{ c.title }}</div>
                <div class="row-sub">{{ c.thread ? c.thread.title : '空集锦' }}</div>
              </div>
              <button class="icon-btn icon-btn-sm" type="button" title="删除集锦" @click.stop="removeCollection(c.id)">
                <Icon name="closeSm" :size="13" />
              </button>
            </div>
          </div>
        </template>
      </div>
    </div>
  </div>
</template>

<style scoped>
.pf {
  display: flex;
  align-items: flex-start;
  gap: 18px;
  padding: 26px 0 18px;
}
.grow {
  flex: 1;
  min-width: 0;
}
.pf-name {
  display: flex;
  align-items: baseline;
  gap: 10px;
}
.pf-name h1 {
  font-size: var(--fs-2xl);
  font-weight: 700;
}
.pf-id {
  font-size: var(--fs-sm);
  color: var(--text-3);
}
.pf-bio {
  margin-top: 4px;
  font-size: var(--fs-sm);
  color: var(--text-2);
}
.pf-stats {
  display: flex;
  gap: 16px;
  margin-top: 10px;
  font-size: var(--fs-xs);
  color: var(--text-3);
}
.pf-stats b {
  color: var(--text-1);
  font-weight: 700;
  margin-right: 3px;
}
.pf-meta {
  margin-left: 6px;
}
.pf-cta {
  display: flex;
  gap: 6px;
  flex-shrink: 0;
}
.row {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 12px 0;
  border-bottom: 1px solid var(--stroke);
  cursor: pointer;
}
.row:hover .row-title {
  color: var(--accent);
}
.row-avatar {
  width: 44px;
  height: 44px;
  border-radius: 10px;
  flex-shrink: 0;
}
.row-title {
  font-size: var(--fs-sm);
  font-weight: 600;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.row-sub {
  margin-top: 2px;
  font-size: var(--fs-xs);
  color: var(--text-3);
}
.row-text {
  margin-top: 4px;
  font-size: var(--fs-sm);
  color: var(--text-2);
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}
.row-chev {
  color: var(--text-4);
  flex-shrink: 0;
}
.cols {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(260px, 1fr));
  gap: 10px;
  padding-top: 6px;
}
.col {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px 12px;
  border-radius: var(--radius-md);
  box-shadow: 0 0 0 1px var(--stroke);
  cursor: pointer;
}
.col:hover {
  box-shadow:
    0 0 0 1px var(--stroke-strong),
    var(--shadow-sm);
}
.col-cover {
  width: 40px;
  height: 40px;
  border-radius: 10px;
  flex-shrink: 0;
}
.ph {
  display: grid;
  place-items: center;
  background: var(--bg-sunken-2);
  color: var(--text-3);
}
</style>
