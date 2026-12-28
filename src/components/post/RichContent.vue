<script setup lang="ts">
import { t } from '../../lib/i18n.ts'
/* 帖子 / 楼中楼的正文：按内容碎片渲染。只合并相邻的同类内容，保留图文与视频的原始顺序。 */
import { computed, reactive, type PropType } from 'vue'
import type { ContentFragment } from '../../bindings'
import { emoticonUrl, registerEmoticon, splitTextEmoticons } from '../../lib/emoticons'
import { openExternal, tiebaLinkRoute, type TiebaLink } from '../../lib/external'
import { picture } from '../../lib/gallery.ts'
import FindText from '../thread/FindText.vue'
import MediaGrid from './MediaGrid.vue'
import VideoPlayer from './VideoPlayer.vue'
import { createTab, navigate, openThread, threadClick, ws } from '../../stores/workspace.ts'

type Block = Extract<ContentFragment, { type: 'image' } | { type: 'video' }>
type Inline = Exclude<ContentFragment, Block>
type Link = Extract<ContentFragment, { type: 'link' }>
type Video = Extract<ContentFragment, { type: 'video' }>

const props = defineProps({
  contents: { type: Array as PropType<ContentFragment[]>, default: () => [] },
  noImage: { type: Boolean, default: false },
  owner: Number,
  highlight: { type: String, default: '' }
})

/** 本组件实例内加载失败的表情 URL，失败后退回 `[描述]` 文字。 */
const failedEmojis = reactive(new Set<string>())

type Section =
  | { kind: 'text'; items: Inline[] }
  | {
      kind: 'images'
      thumbs: string[]
      originals: string[]
      dimensions: { width: number; height: number }[]
      start: number
    }
  | { kind: 'video'; video: Video }
const sections = computed(() => {
  const groups: Section[] = []
  let count = 0
  for (const part of props.contents) {
    const last = groups.at(-1)
    if (part.type === 'image') {
      const { url, thumb } = picture(part)
      if (!url || props.noImage) continue
      const size = { width: part.showWidth, height: part.showHeight }
      if (last?.kind === 'images') {
        last.thumbs.push(thumb)
        last.originals.push(url)
        last.dimensions.push(size)
      } else groups.push({ kind: 'images', thumbs: [thumb], originals: [url], dimensions: [size], start: count })
      count++
    } else if (part.type === 'video') groups.push({ kind: 'video', video: part })
    else if (part.type !== 'tiebaPlus') {
      if (last?.kind === 'text') last.items.push(part)
      else groups.push({ kind: 'text', items: [part] })
    }
  }
  return groups
})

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
    <template v-for="(section, block) in sections" :key="block">
      <p v-if="section.kind === 'text'" class="rich-text selectable">
        <template v-for="(item, i) in section.items" :key="i">
          <template v-if="item.type === 'text'">
            <template v-for="(piece, j) in splitTextEmoticons(item.text)" :key="j">
              <FindText v-if="piece.type === 'text'" :text="piece.text" :query="highlight" />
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
          <span v-else-if="item.type === 'at'" class="rich-at"><FindText :text="item.text" :query="highlight" /></span>
          <a
            v-else-if="item.type === 'link'"
            class="rich-link"
            :href="item.url"
            :title="item.url"
            @click.prevent="openLink(item, $event)"
            @auxclick.middle.prevent="openLink(item, $event)"
            ><FindText :text="item.text || item.url" :query="highlight"
          /></a>
          <span v-else-if="item.type === 'voice'" class="rich-voice"
            >[{{ t('语音', 'Voice message') }}{{ item.duration ? ` ${Math.ceil(item.duration)}″` : '' }}]</span
          >
          <!-- tiebaPlus 是广告，不渲染 -->
        </template>
      </p>
      <MediaGrid
        v-else-if="section.kind === 'images'"
        class="rich-media"
        :images="section.thumbs"
        :full-images="section.originals"
        :owner="owner"
        :offset="section.start"
        :dimensions="section.dimensions"
      />
      <VideoPlayer v-else :video="section.video" :no-image="noImage" />
    </template>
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
.rich > * + * {
  margin-top: var(--space-sm);
}
.rich-text:empty {
  display: none;
}
</style>
