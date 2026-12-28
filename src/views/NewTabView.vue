<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { t } from '../lib/i18n.ts'
import Icon from '../components/ui/Icon.vue'
import { library } from '../stores/library'
import { navigate, openSearch } from '../stores/workspace.ts'
import { loadTopics, topics } from '../stores/explore'
import { BRAND } from '../lib/brand.ts'
import { focusSearch } from '../stores/ui.ts'
import type { TopicItem } from '../bindings'

defineProps({ tabId: String, route: Object, pane: String, reload: Number })

const recent = computed(() => library.recent.slice(0, 8))
const hotTopics = computed(() => topics.value.slice(0, 6))

onMounted(() => loadTopics().catch(() => undefined))

function goTopic(topic: TopicItem) {
  openSearch(topic.topicName)
}
</script>

<template>
  <div class="nt">
    <div class="nt-inner">
      <div class="nt-mark"><Icon name="brandChat" :size="26" /></div>
      <h1>{{ BRAND.name }}</h1>
      <p class="nt-sub">{{ BRAND.slogan }}</p>
      <button class="input nt-search" type="button" @click="focusSearch">
        <Icon name="search" :size="18" />
        <span class="grow">{{
          t('搜索帖子、贴吧或粘贴贴吧链接', 'Search threads or forums, or paste a Tieba link')
        }}</span>
        <span class="kbd">Ctrl K</span>
      </button>

      <div v-if="recent.length" class="sec-head">
        <h2>{{ t('常逛的吧', 'Recent forums') }}</h2>
      </div>
      <div v-if="recent.length" class="nt-forums">
        <button
          v-for="f in recent"
          :key="f.id"
          class="chip nt-chip"
          type="button"
          @click="navigate({ view: 'bar', forumId: f.id })"
        >
          <img :src="f.avatar" alt="" style="width: 20px; height: 20px; border-radius: 6px" />{{ f.name }}
        </button>
      </div>

      <div v-if="hotTopics.length" class="sec-head">
        <h2>{{ t('热议话题', 'Trending topics') }}</h2>
      </div>
      <ol class="nt-topics">
        <li v-for="(topic, i) in hotTopics" :key="topic.topicId" @click="goTopic(topic)">
          <span class="topic-rank num">{{ i + 1 }}</span>
          <span class="topic-title">{{ topic.topicName }}</span>
          <span class="badge" :class="topic.tag === 1 ? 'badge-new' : 'badge-hot'">{{
            topic.tag === 1 ? t('新', 'New') : t('热', 'Hot')
          }}</span>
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
  width: 100%;
  text-align: left;
  cursor: text;
  color: var(--text-3);
  margin-top: 22px;
  height: 40px;
  border-radius: var(--radius-md);
  background: var(--bg-sunken);
  box-shadow: none;
}
.nt-search .grow {
  min-width: 0;
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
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
