<script setup lang="ts">
/* 帖子 / 楼中楼的正文：按内容碎片渲染。图片、视频单独成块排在文字后面，其余内联。 */
import { computed, type PropType } from 'vue'
import type { ContentFragment } from '../../bindings'
import { openExternal, tiebaLinkRoute, type TiebaLink } from '../../lib/external'
import MediaGrid from './MediaGrid.vue'
import { createTab, navigate, ws } from '../../stores/workspace.ts'

type Block = Extract<ContentFragment, { type: 'image' } | { type: 'video' }>
type Inline = Exclude<ContentFragment, Block>
type Link = Extract<ContentFragment, { type: 'link' }>
type Video = Extract<ContentFragment, { type: 'video' }>

const props = defineProps({
  contents: { type: Array as PropType<ContentFragment[]>, default: () => [] },
  noImage: { type: Boolean, default: false }
})

const inline = computed(() =>
  props.contents.filter((item): item is Inline => item.type !== 'image' && item.type !== 'video')
)
const images = computed(() =>
  props.contents.flatMap((item) => (item.type === 'image' ? [item.url960 || item.url720 || item.urlOrigin] : []))
)
const videos = computed(() => props.contents.filter((item): item is Video => item.type === 'video'))

function openLink(item: Link, event: MouseEvent): void {
  const route: TiebaLink | null = tiebaLinkRoute(item.url)
  if (!route) {
    openExternal(item.url)
    return
  }
  if (event.ctrlKey || event.metaKey) createTab(ws.focused, route)
  else navigate(route)
}
</script>

<template>
  <div class="rich">
    <p v-if="inline.length" class="rich-text selectable">
      <template v-for="(item, i) in inline" :key="i">
        <template v-if="item.type === 'text'">{{ item.text }}</template>
        <!-- 表情图片表还没移植，先用 [描述] 占位 -->
        <span v-else-if="item.type === 'emoji'" class="rich-emoji">[{{ item.desc || item.id }}]</span>
        <span v-else-if="item.type === 'at'" class="rich-at">{{ item.text }}</span>
        <a
          v-else-if="item.type === 'link'"
          class="rich-link"
          :href="item.url"
          :title="item.url"
          @click.prevent="openLink(item, $event)"
          >{{ item.text || item.url }}</a
        >
        <span v-else-if="item.type === 'voice'" class="rich-voice"
          >[语音{{ item.duration ? ` ${Math.ceil(item.duration)}″` : '' }}]</span
        >
        <!-- tiebaPlus 是广告，不渲染 -->
      </template>
    </p>
    <MediaGrid v-if="!noImage && images.length" class="rich-media" :images="images" />
    <video
      v-for="video in videos"
      :key="video.src"
      class="rich-video"
      :src="video.src"
      :poster="video.coverSrc"
      controls
      preload="metadata"
    ></video>
  </div>
</template>

<style scoped>
.rich-text {
  white-space: pre-wrap;
  overflow-wrap: anywhere;
}
.rich-emoji,
.rich-voice {
  color: var(--text-3);
}
.rich-at {
  color: var(--accent);
}
.rich-link {
  color: var(--accent);
  text-decoration: none;
}
.rich-link:hover {
  text-decoration: underline;
}
.rich-media {
  margin-top: 8px;
}
.rich-video {
  display: block;
  max-width: 100%;
  max-height: 420px;
  margin-top: 8px;
  border-radius: var(--radius-md);
  background: #000;
}
</style>
