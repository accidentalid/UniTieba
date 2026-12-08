<script setup lang="ts">
import { computed, onMounted } from 'vue'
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
  return tag === 1 ? '新' : '热'
}
</script>

<template>
  <section v-if="shown.length" class="rp">
    <div class="rp-title">
      <span><Icon name="flame" :size="16" />热议话题</span>
    </div>
    <button v-for="(t, i) in shown" :key="t.topicId" class="rp-item topic" type="button" @click="go(t)">
      <span class="topic-rank num">{{ i + 1 }}</span>
      <span class="topic-title">{{ t.topicName }}</span>
      <span class="badge" :class="t.tag === 1 ? 'badge-new' : 'badge-hot'" style="flex-shrink: 0">{{
        tagOf(t.tag)
      }}</span>
    </button>
  </section>
</template>
