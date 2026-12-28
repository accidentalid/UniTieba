<script setup lang="ts">
import { computed, nextTick, ref } from 'vue'
import Icon from '../components/ui/Icon.vue'
import { formatCount, forumLabel } from '../lib/format.ts'
import { t } from '../lib/i18n.ts'
import type { MiniItem } from './model.ts'

const props = defineProps<{ item: MiniItem; reading: boolean }>()
defineEmits<{ open: []; forum: [] }>()

const expanded = ref(false)
const toggle = ref<HTMLButtonElement>()
const failed = ref(new Set<string>())
const failedEmojis = ref(new Set<string>())
const pictures = computed(() => props.item.images.map((urls) => urls.find((url) => !failed.value.has(url))))
const imageLabel = computed(() => {
  if (expanded.value) return t('收起图片', 'Hide images')
  const count = props.item.images.length
  return t(`查看 ${count} 张图片`, count === 1 ? 'Show 1 image' : `Show ${count} images`)
})

function retry(index: number) {
  for (const url of props.item.images[index] ?? []) failed.value.delete(url)
}

async function toggleImages() {
  expanded.value = !expanded.value
  failed.value.clear()
  if (!expanded.value) {
    await nextTick()
    toggle.value?.scrollIntoView({ block: 'nearest' })
  }
}
</script>

<template>
  <article :data-mini-id="item.id" :class="{ reading }">
    <template v-if="reading">
      <header class="meta">
        <span class="author truncate">{{ item.author || t('吧友', 'Member') }}</span>
        <span v-if="item.op" class="op">{{ t('楼主', 'OP') }}</span>
        <span>{{ item.time }}</span>
        <span v-if="item.floor" class="push num">#{{ item.floor }}</span>
      </header>
      <p v-if="item.body?.length" class="body selectable">
        <template v-for="(piece, index) in item.body" :key="index">
          <template v-if="piece.type === 'text'">{{ piece.text }}</template>
          <img
            v-else-if="!failedEmojis.has(piece.url)"
            class="rich-emoji"
            :src="piece.url"
            :alt="`[${piece.desc}]`"
            :title="piece.desc"
            loading="lazy"
            draggable="false"
            @error="failedEmojis.add(piece.url)"
          />
          <template v-else>[{{ piece.desc }}]</template>
        </template>
      </p>
      <p v-else-if="!item.images.length" class="note">
        {{ t('请在主窗口查看此内容', 'View this content in the main window.') }}
      </p>
    </template>
    <button v-else type="button" class="story" @click="$emit('open')">
      <span class="headline">{{
        item.title || item.text || (item.images.length ? t('图片帖', 'Photo post') : t('查看帖子', 'View thread'))
      }}</span>
      <span v-if="item.text && item.title && item.text !== item.title" class="summary">{{ item.text }}</span>
    </button>

    <footer v-if="!reading || item.images.length || item.likes || item.replies" class="meta">
      <template v-if="!reading">
        <button
          v-if="item.forum"
          type="button"
          class="forum truncate"
          :title="forumLabel(item.forum)"
          @click="$emit('forum')"
        >
          {{ forumLabel(item.forum) }}
        </button>
        <span v-else class="truncate">{{ item.author }}</span>
        <span v-if="item.time">{{ item.time }}</span>
      </template>
      <button
        v-if="item.images.length"
        ref="toggle"
        type="button"
        class="images num"
        :class="{ push: !reading }"
        :aria-expanded="expanded"
        :title="imageLabel"
        @click="toggleImages"
      >
        <Icon name="image" :size="14" />{{ imageLabel }}
        <Icon :name="expanded ? 'chevronUp' : 'chevronDown'" :size="10" />
      </button>
      <span v-if="reading && item.likes" class="num" :title="t('点赞', 'Likes')"
        ><Icon name="thumb" :size="13" />{{ formatCount(item.likes) }}</span
      >
      <span
        v-if="!reading || item.replies"
        class="num"
        :class="{ push: !reading && !item.images.length }"
        :title="t('回复', 'Replies')"
        ><Icon name="comment" :size="13" />{{ formatCount(item.replies) }}</span
      >
    </footer>

    <!-- 折叠时不创建图片节点，避免信息流预加载缩略图。 -->
    <div v-if="expanded" class="pictures">
      <template v-for="(url, index) in pictures" :key="index">
        <button v-if="!url" type="button" class="btn btn-sm" @click="retry(index)">
          <Icon name="refresh" :size="14" />{{ t('重新加载图片', 'Retry image') }}
        </button>
        <img
          v-else
          :src="url"
          :alt="t(`图片 ${index + 1}`, `Image ${index + 1}`)"
          loading="lazy"
          decoding="async"
          @error="failed.add(url)"
        />
      </template>
      <button type="button" class="btn btn-ghost btn-sm" @click="toggleImages">
        {{ t('收起图片', 'Hide images') }}<Icon name="chevronUp" :size="12" />
      </button>
    </div>
  </article>
</template>

<style scoped>
article {
  padding: var(--space-md) var(--space-sm);
  border-bottom: 1px solid var(--stroke);
  overflow-wrap: anywhere;
}
.story {
  display: block;
  width: 100%;
}
.headline,
.summary {
  display: -webkit-box;
  -webkit-box-orient: vertical;
  -webkit-line-clamp: 2;
  overflow: hidden;
}
.headline {
  font-weight: 600;
  font-size: var(--fs-md);
  line-height: 1.45;
  transition: color var(--dur-1);
}
.story:hover .headline,
.forum:hover,
.images:hover,
.images[aria-expanded='true'] {
  color: var(--accent);
}
.summary {
  margin-top: var(--space-xs);
  font-size: var(--fs-sm);
  color: var(--text-2);
}
.meta {
  display: flex;
  align-items: center;
  gap: var(--space-sm);
  font-size: var(--fs-xs);
  color: var(--text-3);
  white-space: nowrap;
}
footer {
  margin-top: var(--space-sm);
  flex-wrap: wrap;
}
.meta .num {
  display: inline-flex;
  align-items: center;
  gap: var(--space-xs);
}
.push {
  margin-left: auto;
}
.truncate {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
}
.forum {
  color: var(--text-2);
}
.images {
  border-radius: var(--radius-sm);
  padding: 2px var(--space-xs);
  color: var(--accent);
  background: var(--accent-soft);
}
.images:hover {
  background: var(--bg-subtle-hover);
}
.author {
  font-size: var(--fs-sm);
  color: var(--text-1);
  font-weight: 600;
}
.op {
  color: var(--accent);
  padding-inline: var(--space-xs);
  background: var(--accent-soft);
  border-radius: var(--radius-xs);
  font-weight: 600;
  font-size: var(--fs-2xs);
}
.reading {
  padding-block: var(--space-lg);
}
.body,
.note {
  margin-top: var(--space-sm);
  white-space: pre-wrap;
  line-height: var(--lh-body);
  font-size: var(--fs-body);
}
.note {
  font-size: var(--fs-sm);
  color: var(--text-3);
}
.pictures {
  margin-top: var(--space-sm);
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  justify-items: center;
  gap: var(--space-sm);
}
.pictures img {
  border-radius: var(--radius-sm);
}
</style>
