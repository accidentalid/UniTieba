<script setup lang="ts">
import { t } from '../../lib/i18n.ts'
/* 帖子内的内置视频播放器：默认只显示封面与时长，点击再加载视频流；无图模式不拉封面，播不了时给出重试与浏览器打开。 */
import { computed, ref, type PropType } from 'vue'
import type { ContentFragment } from '../../bindings'
import Icon from '../ui/Icon.vue'
import { openExternal } from '../../lib/external'
import { formatCount } from '../../lib/format'

type VideoFragment = Extract<ContentFragment, { type: 'video' }>

const props = defineProps({
  video: { type: Object as PropType<VideoFragment>, required: true },
  noImage: { type: Boolean, default: false }
})

const playing = ref(false)
const failed = ref(false)
const coverFailed = ref(false)

const durationText = computed(() => {
  const total = Math.max(0, Math.floor(props.video.duration))
  if (!total) return ''
  const h = Math.floor(total / 3600)
  const m = Math.floor((total % 3600) / 60)
  const s = total % 60
  const pad = (n: number) => String(n).padStart(2, '0')
  return h > 0 ? `${h}:${pad(m)}:${pad(s)}` : `${m}:${pad(s)}`
})

const ratioStyle = computed(() => {
  const { width, height } = props.video
  if (!width || !height) return { aspectRatio: '16 / 9' }
  const ratio = Math.min(21 / 9, Math.max(9 / 16, width / height))
  return { aspectRatio: String(ratio) }
})

function start() {
  failed.value = false
  playing.value = true
}
</script>

<template>
  <div class="vp">
    <div v-if="failed" class="vp-fallback">
      <Icon name="info" :size="18" />
      <span class="vp-msg">{{ t('视频无法在内置播放器播放', 'The built-in player cannot play this video.') }}</span>
      <div class="vp-actions">
        <button class="btn btn-sm" type="button" @click="start">
          <Icon name="refresh" :size="13" />{{ t('重试', 'Retry') }}
        </button>
        <button class="btn btn-sm" type="button" @click="openExternal(video.src)">
          <Icon name="link" :size="13" />{{ t('浏览器打开', 'Open in browser') }}
        </button>
      </div>
    </div>

    <video
      v-else-if="playing"
      class="vp-video"
      :src="video.src"
      :poster="noImage || coverFailed ? undefined : video.coverSrc || undefined"
      controls
      autoplay
      playsinline
      preload="metadata"
      @error="failed = true"
    ></video>

    <button v-else-if="noImage" class="vp-noimg" type="button" @click="start">
      <span class="vp-play-mini" aria-hidden="true">
        <svg viewBox="0 0 24 24" width="14" height="14"><path fill="currentColor" d="M8 5.14v14l11-7-11-7Z" /></svg>
      </span>
      <span class="vp-noimg-label">{{ t('视频', 'Video') }}{{ durationText ? ` · ${durationText}` : '' }}</span>
      <span class="vp-noimg-hint">{{ t('点击播放', 'Click to play') }}</span>
    </button>

    <button
      v-else
      class="vp-poster"
      type="button"
      :style="ratioStyle"
      :aria-label="t('播放视频', 'Play video')"
      @click="start"
    >
      <img
        v-if="video.coverSrc && !coverFailed"
        class="vp-cover"
        :src="video.coverSrc"
        alt=""
        loading="lazy"
        draggable="false"
        @error="coverFailed = true"
      />
      <span class="vp-play" aria-hidden="true">
        <svg viewBox="0 0 24 24" width="24" height="24"><path fill="currentColor" d="M8 5.14v14l11-7-11-7Z" /></svg>
      </span>
      <span v-if="durationText || video.viewNum > 0" class="vp-meta num">
        <span v-if="video.viewNum > 0"
          >{{ formatCount(video.viewNum) }} {{ t('次播放', video.viewNum === 1 ? 'view' : 'views') }}</span
        >
        <span v-if="durationText">{{ durationText }}</span>
      </span>
    </button>
  </div>
</template>

<style scoped>
.vp {
  margin-top: 8px;
}
.vp-poster {
  position: relative;
  display: block;
  width: 100%;
  max-width: 560px;
  max-height: 420px;
  border-radius: var(--radius-md);
  overflow: hidden;
  background: #111;
  border: 1px solid var(--border);
  padding: 0;
  cursor: pointer;
}
.vp-cover {
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
  transition: transform 0.2s ease;
}
.vp-poster:hover .vp-cover {
  transform: scale(1.015);
}
.vp-play {
  position: absolute;
  inset: 0;
  margin: auto;
  width: 54px;
  height: 54px;
  border-radius: 50%;
  display: flex;
  align-items: center;
  justify-content: center;
  padding-left: 3px;
  background: rgba(0, 0, 0, 0.56);
  color: #fff;
  backdrop-filter: blur(6px);
  transition:
    background 0.15s ease,
    transform 0.15s ease;
}
.vp-poster:hover .vp-play {
  background: var(--accent);
  transform: scale(1.05);
}
.vp-meta {
  position: absolute;
  right: 10px;
  bottom: 10px;
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 3px 8px;
  border-radius: 999px;
  background: rgba(0, 0, 0, 0.62);
  color: #fff;
  font-size: var(--fs-2xs);
}
.vp-video {
  display: block;
  max-width: 100%;
  max-height: 420px;
  border-radius: var(--radius-md);
  background: #000;
}
.vp-noimg {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  padding: 8px 12px;
  border-radius: var(--radius-md);
  border: 1px solid var(--border);
  background: var(--bg-sunken);
  color: var(--text-1);
  font-size: var(--fs-sm);
  cursor: pointer;
}
.vp-noimg:hover {
  border-color: var(--accent);
}
.vp-play-mini {
  width: 24px;
  height: 24px;
  border-radius: 50%;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  padding-left: 2px;
  background: var(--accent);
  color: var(--accent-ink);
}
.vp-noimg-hint {
  font-size: var(--fs-xs);
  color: var(--text-3);
}
.vp-fallback {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 10px;
  padding: 12px 14px;
  border-radius: var(--radius-md);
  border: 1px solid var(--border);
  background: var(--bg-sunken);
  color: var(--text-2);
  font-size: var(--fs-sm);
}
.vp-msg {
  flex: 1;
  min-width: 160px;
}
.vp-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}
</style>
