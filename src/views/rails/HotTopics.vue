<script setup>
import Icon from '../../components/ui/Icon.vue'
import { HOT_TOPICS } from '../../lib/data.js'
import { openThread, openSearch } from '../../stores/workspace.js'
import { content } from '../../stores/content.js'

function go(t) {
  if (t.threadId) openThread(t.threadId)
  else {
    content.searchHistory = [t.query, ...content.searchHistory.filter((x) => x !== t.query)].slice(0, 8)
    openSearch(t.query)
  }
}
</script>

<template>
  <section class="rp">
    <div class="rp-title">
      <span><Icon name="flame" :size="16" />热议话题</span>
    </div>
    <button v-for="t in HOT_TOPICS" :key="t.rank" class="rp-item topic" type="button" @click="go(t)">
      <span class="topic-rank num">{{ t.rank }}</span>
      <span class="topic-title">{{ t.title }}</span>
      <span class="badge" :class="'badge-' + t.badgeType" style="flex-shrink: 0">{{ t.badge }}</span>
    </button>
  </section>
</template>
