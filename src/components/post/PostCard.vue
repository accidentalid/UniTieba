<script setup>
import { computed } from 'vue'
import Icon from '../ui/Icon.vue'
import LevelBadge from '../ui/LevelBadge.vue'
import MediaGrid from './MediaGrid.vue'
import { openThread, navigate } from '../../stores/workspace.js'
import { forum, ts } from '../../stores/content.js'
import { settings } from '../../stores/settings.js'
import { openCtx } from '../../stores/ui'

const props = defineProps({
  thread: { type: Object, required: true },
  layout: { type: String, default: 'card' }, // card | divider
  showForum: { type: Boolean, default: true },
  pinned: { type: Boolean, default: false }
})
const emit = defineEmits(['open'])

const f = computed(() => forum(props.thread.forumId))
const s = computed(() => ts(props.thread.id))

function side() {
  openThread(props.thread.id, { middle: true })
}
function onClick(e) {
  if (e.target.closest('button, .mgrid-item, a')) return
  emit('open', props.thread)
  openThread(props.thread.id, { ctrl: e.ctrlKey || e.metaKey, shift: e.shiftKey })
}
function more(e) {
  openCtx('thread', e, { id: props.thread.id })
}
</script>

<template>
  <article
    class="post-card"
    :class="{ 'is-divider': layout === 'divider' }"
    data-ctx="thread"
    :data-id="thread.id"
    role="button"
    tabindex="0"
    @click="onClick"
    @auxclick.middle.prevent="side"
    @keydown.enter="openThread(thread.id)"
  >
    <header class="pc-head">
      <img class="avatar pc-avatar" :src="thread.authorAvatar" alt="" draggable="false" />
      <div class="pc-who">
        <div class="pc-author">
          {{ thread.author }}
          <LevelBadge :level="thread.authorLevel" :show-title="false" />
        </div>
        <div class="pc-meta">
          <span>{{ thread.time }}</span>
          <span v-if="settings.showUserId"> · IP {{ thread.ip }}</span>
        </div>
      </div>
      <span v-if="pinned" class="pc-pin"><Icon name="pinFilled" :size="13" />置顶</span>
      <a
        v-if="showForum && f"
        class="pc-forum"
        :title="`进入 ${f.displayName}`"
        @click.stop="navigate({ view: 'bar', forumId: f.id })"
      >
        <img :src="f.avatar" alt="" style="width: 16px; height: 16px; border-radius: 4px" draggable="false" />
        {{ f.displayName }}
      </a>
    </header>

    <div class="pc-text">
      <h3 class="pc-title"><span v-if="thread.isGood" class="badge badge-good pc-good">精</span>{{ thread.title }}</h3>
      <p class="pc-excerpt">{{ thread.excerpt }}</p>
    </div>

    <MediaGrid v-if="!settings.noImageMode" class="pc-media" :images="thread.images" :compact="layout === 'divider'" />

    <footer class="pc-foot" @click.stop @auxclick.stop>
      <span class="pc-stat"
        ><Icon name="comment" :size="14" /><span class="num">{{ thread.replyCount }}</span></span
      >
      <span class="pc-stat" :style="s.liked ? { color: 'var(--accent)' } : null">
        <Icon :name="s.liked ? 'thumbFilled' : 'thumb'" :size="14" /><span class="num">{{ s.likes }}</span>
      </span>
      <span class="pc-stat"
        ><Icon name="eye" :size="14" /><span class="num">{{ thread.views }}</span></span
      >
      <span class="pc-actions">
        <button class="icon-btn icon-btn-sm" type="button" title="在另一侧窗格打开 (Shift+点击)" @click="side">
          <Icon name="sideOpen" :size="16" />
        </button>
        <button class="icon-btn icon-btn-sm" type="button" title="更多" @click="more">
          <Icon name="more" :size="16" />
        </button>
      </span>
    </footer>
  </article>
</template>

<style scoped>
.pc-good {
  margin-right: 6px;
  vertical-align: 3px;
}
</style>
