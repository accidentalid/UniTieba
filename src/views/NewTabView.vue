<script setup>
import { ref } from 'vue'
import Icon from '../components/ui/Icon.vue'
import { recentForums } from '../stores/content.js'
import { navigate, openSearch } from '../stores/workspace.js'
import { HOT_TOPICS, HOME_CHANNELS } from '../lib/data.js'
import { BRAND } from '../lib/brand.js'

const props = defineProps({ tabId: String, route: Object, pane: String })
const q = ref('')
const channels = HOME_CHANNELS

function search() {
  if (q.value.trim()) openSearch(q.value.trim())
}
</script>

<template>
  <div class="nt">
    <div class="nt-inner">
      <div class="nt-mark"><Icon name="brandChat" :size="26" /></div>
      <h1>{{ BRAND.name }}</h1>
      <p class="nt-sub">{{ BRAND.slogan }}</p>
      <div class="input nt-search">
        <Icon name="search" :size="18" />
        <input v-model="q" placeholder="搜索帖子、贴吧，回车搜索" spellcheck="false" @keydown.enter="search" />
        <span class="kbd">Ctrl K</span>
      </div>

      <div class="sec-head"><h2>常逛的吧</h2></div>
      <div class="nt-forums">
        <button
          v-for="f in recentForums.slice(0, 8)"
          :key="f.id"
          class="chip nt-chip"
          type="button"
          @click="navigate({ view: 'bar', forumId: f.id })"
        >
          <img :src="f.avatar" alt="" style="width: 20px; height: 20px; border-radius: 6px" />{{ f.displayName }}
        </button>
      </div>

      <div class="sec-head"><h2>热议话题</h2></div>
      <ol class="nt-topics">
        <li v-for="t in HOT_TOPICS.slice(0, 6)" :key="t.rank">
          <span class="topic-rank num">{{ t.rank }}</span>
          <span class="topic-title">{{ t.title }}</span>
          <span class="badge" :class="'badge-' + t.badgeType">{{ t.badge }}</span>
        </li>
      </ol>
    </div>
  </div>
</template>

<style scoped>
.nt {
  min-height: 100%;
  display: flex;
  justify-content: center;
  padding: 72px 32px 60px;
}
.nt-inner {
  width: min(100%, 560px);
  display: flex;
  flex-direction: column;
}
.nt-mark {
  width: 52px;
  height: 52px;
  border-radius: 16px;
  background: var(--accent);
  color: var(--on-accent);
  display: grid;
  place-items: center;
  box-shadow: var(--shadow-md);
}
h1 {
  margin-top: 18px;
  font-size: var(--fs-2xl);
  font-weight: 700;
}
.nt-sub {
  color: var(--text-3);
  font-size: var(--fs-sm);
  margin-top: 4px;
}
.nt-search {
  margin-top: 22px;
  height: 40px;
  border-radius: var(--radius-md);
  background: var(--bg-sunken);
  box-shadow: none;
}
.nt-search:focus-within {
  background: var(--bg-input);
  box-shadow:
    inset 0 0 0 1px var(--accent),
    0 0 0 3px var(--accent-ring);
}
.nt-forums {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}
.nt-chip {
  height: 32px;
}
.nt-topics {
  list-style: none;
  margin: 0;
  padding: 0;
}
.nt-topics li {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px 0;
  border-bottom: 1px solid var(--stroke);
  cursor: pointer;
}
.nt-topics li:last-child {
  border-bottom: 0;
}
.nt-topics li:hover .topic-title {
  color: var(--accent);
}
</style>
