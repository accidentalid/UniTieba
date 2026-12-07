<script setup>
import { computed } from 'vue'
import SegmentedControl from '../../components/ui/SegmentedControl.vue'
import { HOT_THREADS } from '../../lib/data.js'
import { content } from '../../stores/content.js'
import { openThread } from '../../stores/workspace.js'

const list = computed(() => HOT_THREADS[content.hotRankType] || [])
const opts = [
  { value: 'views', label: '浏览' },
  { value: 'likes', label: '点赞' }
]
</script>

<template>
  <section class="rp">
    <div class="rp-title">
      <span>热门榜单</span>
      <SegmentedControl
        v-model="content.hotRankType"
        :options="opts"
        style="transform: scale(0.86); transform-origin: right center"
      />
    </div>
    <button v-for="it in list" :key="it.rank" class="rp-item board" type="button" @click="openThread(it.threadId)">
      <span class="topic-rank num">{{ it.rank }}</span>
      <img
        :src="it.cover"
        alt=""
        style="width: 44px; height: 32px; border-radius: 6px; object-fit: cover; flex-shrink: 0"
      />
      <span class="grow">
        <span class="tag">{{ it.tag }}</span>
        <span class="stat num">{{ it.stat }}</span>
      </span>
    </button>
  </section>
</template>

<style scoped>
.board .grow {
  display: flex;
  flex-direction: column;
  gap: 1px;
  min-width: 0;
}
.tag {
  font-size: var(--fs-xs);
  font-weight: 600;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.stat {
  font-size: var(--fs-2xs);
  color: var(--text-3);
}
</style>
