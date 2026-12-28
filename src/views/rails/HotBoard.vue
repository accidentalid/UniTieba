<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { t } from '../../lib/i18n.ts'
import SegmentedControl from '../../components/ui/SegmentedControl.vue'
import { BANG_TABS, loadThreadBang, threadBang } from '../../stores/explore'
import { openThreadCard, threadClick } from '../../stores/workspace.ts'
import { formatCount } from '../../lib/format'

const tab = ref<string>(BANG_TABS[0].value)
const list = computed(() => (threadBang(tab.value) ?? []).slice(0, 8))

// 榜单是单页接口：拉不到就不显示这一栏
onMounted(() => loadThreadBang(tab.value).catch(() => undefined))
watch(tab, (code) => loadThreadBang(code).catch(() => undefined))
</script>

<template>
  <section v-if="list.length" class="rp">
    <div class="rp-title">
      <span>{{ t('热门榜单', 'Top threads') }}</span>
      <SegmentedControl
        v-model="tab"
        :options="[...BANG_TABS]"
        style="transform: scale(0.86); transform-origin: right center"
      />
    </div>
    <button
      v-for="(card, i) in list"
      :key="card.id"
      class="rp-item board"
      type="button"
      @click="openThreadCard(card, threadClick($event))"
      @auxclick.middle.prevent="openThreadCard(card, threadClick($event))"
    >
      <span class="topic-rank num">{{ i + 1 }}</span>
      <img
        v-if="card.thumbnails[0]"
        :src="card.thumbnails[0]"
        alt=""
        style="width: 44px; height: 32px; border-radius: 6px; object-fit: cover; flex-shrink: 0"
        draggable="false"
      />
      <span class="grow">
        <span class="tag">{{ card.title || card.summary }}</span>
        <span class="stat num">
          {{ card.forum.name }} ·
          {{
            card.viewNum > 0
              ? `${formatCount(card.viewNum)} ${t('浏览', card.viewNum === 1 ? 'view' : 'views')}`
              : `${formatCount(card.agreeNum)} ${t('赞', card.agreeNum === 1 ? 'like' : 'likes')} · ${formatCount(card.replyNum)} ${t('回复', card.replyNum === 1 ? 'reply' : 'replies')}`
          }}
        </span>
      </span>
    </button>
  </section>
</template>

<style scoped>
.rp-title {
  flex-wrap: wrap;
}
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
