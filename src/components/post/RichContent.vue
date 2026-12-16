<script setup lang="ts">
/* 帖子 / 楼中楼的正文：按内容碎片渲染。图片、视频单独成块排在文字后面，其余内联。 */
import { computed, reactive, type PropType } from 'vue'
import type { ContentFragment } from '../../bindings'
import { emoticonUrl, registerEmoticon, splitTextEmoticons } from '../../lib/emoticons'
import { openExternal, tiebaLinkRoute, type TiebaLink } from '../../lib/external'
import MediaGrid from './MediaGrid.vue'
import VideoPlayer from './VideoPlayer.vue'
import { createTab, navigate, openThread, threadClick, ws } from '../../stores/workspace.ts'

type Block = Extract<ContentFragment, { type: 'image' } | { type: 'video' }>
type Inline = Exclude<ContentFragment, Block>
type Link = Extract<ContentFragment, { type: 'link' }>
type Video = Extract<ContentFragment, { type: 'video' }>

const props = defineProps({
  contents: { type: Array as PropType<ContentFragment[]>, default: () => [] },
  noImage: { type: Boolean, default: false }
})

/** 本组件实例内加载失败的表情 URL，失败后退回 `[描述]` 文字。 */
const failedEmojis = reactive(new Set<string>())

const inline = computed(() =>
  props.contents.filter((item): item is Inline => item.type !== 'image' && item.type !== 'video')
)
const images = computed(() =>
  props.contents.flatMap((item) => (item.type === 'image' ? [item.url960 || item.url720 || item.urlOrigin] : []))
)
const fullImages = computed(() =>
  props.contents.flatMap((item) => (item.type === 'image' ? [item.urlOrigin || item.url960 || item.url720] : []))
)
const videos = computed(() => props.contents.filter((item): item is Video => item.type === 'video'))

function emojiSrc(id: string, desc: string): string | null {
  registerEmoticon(id, desc)
  const url = emoticonUrl(id, desc)
  return url && !failedEmojis.has(url) ? url : null
}

function openLink(item: Link, event: MouseEvent): void {
  const route: TiebaLink | null = tiebaLinkRoute(item.url)
  if (!route) {
    openExternal(item.url)
    return
  }
  if (route.view === 'thread') {
    openThread(route.threadId, {
      ...threadClick(event),
      page: route.page,
      postId: route.postId,
      commentId: route.commentId
    })
  } else if (event.ctrlKey || event.metaKey) createTab(ws.focused, route)
  else navigate(route)
}
</script>

<template>
  <div class="rich">
    <p v-if="inline.length" class="rich-text selectable">
      <template v-for="(item, i) in inline" :key="i">
        <template v-if="item.type === 'text'">
          <template v-for="(piece, j) in splitTextEmoticons(item.text)" :key="j">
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
            <span v-else class="rich-emoji-fallback">[{{ piece.desc }}]</span>
          </template>
        </template>
        <template v-else-if="item.type === 'emoji'">
          <img
            v-if="emojiSrc(item.id, item.desc)"
            class="rich-emoji"
            :src="emojiSrc(item.id, item.desc)!"
            :alt="`[${item.desc || item.id}]`"
            :title="item.desc || item.id"
            loading="lazy"
            draggable="false"
            @error="failedEmojis.add(emojiSrc(item.id, item.desc)!)"
          />
          <span v-else class="rich-emoji-fallback">[{{ item.desc || item.id }}]</span>
        </template>
        <span v-else-if="item.type === 'at'" class="rich-at">{{ item.text }}</span>
        <a
          v-else-if="item.type === 'link'"
          class="rich-link"
          :href="item.url"
          :title="item.url"
          @click.prevent="openLink(item, $event)"
          @auxclick.middle.prevent="openLink(item, $event)"
          >{{ item.text || item.url }}</a
        >
        <span v-else-if="item.type === 'voice'" class="rich-voice"
          >[语音{{ item.duration ? ` ${Math.ceil(item.duration)}″` : '' }}]</span
        >
        <!-- tiebaPlus 是广告，不渲染 -->
      </template>
    </p>
    <MediaGrid
      v-if="!noImage && images.length"
      class="rich-media"
      :images="images"
      :full-images="fullImages"
      fixed-thumb
    />
    <VideoPlayer v-for="video in videos" :key="video.src" :video="video" :no-image="noImage" />
  </div>
</template>

<style scoped>
.rich-text {
  white-space: pre-wrap;
  overflow-wrap: anywhere;
}
.rich-emoji-fallback,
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
</style>
