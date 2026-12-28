<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { t } from '../../lib/i18n.ts'
import Icon from '../../components/ui/Icon.vue'
import { loadTopics, topics } from '../../stores/explore'
import { openSearch } from '../../stores/workspace.ts'
import type { TopicItem } from '../../bindings'

const shown = computed(() => topics.value.slice(0, 8))

onMounted(() => {
  // 话题榜拉不到就不显示这一栏，下次进首页会再试
  loadTopics().catch(() => undefined)
})

function go(topic: TopicItem) {
  // 话题没有独立的接口：按话题名搜帖子
  openSearch(topic.topicName)
}

/** 话题标记（对照 Oolong 的 topicTag：1 新话题，2 热门）。 */
function tagOf(tag: number): string {
  return tag === 1 ? t('新', 'New') : t('热', 'Hot')
}
</script>

<template>
  <section v-if="shown.length" class="rp">
    <div class="rp-title">
      <span class="topics-heading"><Icon name="flame" :size="16" />{{ t('热议话题', 'Trending topics') }}</span>
    </div>
    <button v-for="(topic, i) in shown" :key="topic.topicId" class="rp-item topic" type="button" @click="go(topic)">
      <span class="topic-rank num">{{ i + 1 }}</span>
      <span class="topic-title">{{ topic.topicName }}</span>
      <span class="badge" :class="topic.tag === 1 ? 'badge-new' : 'badge-hot'" style="flex-shrink: 0">{{
        tagOf(topic.tag)
      }}</span>
    </button>
  </section>
</template>

<style scoped>
.topics-heading {
  display: inline-flex;
  align-items: center;
  gap: var(--space-xs);
}
</style>
