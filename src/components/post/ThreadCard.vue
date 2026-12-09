<script setup lang="ts">
/* 真实数据的帖子卡片：首页信息流、吧内帖子列表、搜索结果共用。 */
import { computed, type PropType } from 'vue'
import Icon from '../ui/Icon.vue'
import Avatar from '../ui/Avatar.vue'
import MediaGrid from './MediaGrid.vue'
import { openThreadCard, openUser, navigate } from '../../stores/workspace.ts'
import { rememberForum } from '../../stores/library'
import { avatarUrl, formatCount, timeAgo } from '../../lib/format'
import type { ThreadCard } from '../../lib/models'
import { settings } from '../../stores/settings.ts'
import { openCtx } from '../../stores/ui'

const props = defineProps({
  card: { type: Object as PropType<ThreadCard>, required: true },
  layout: { type: String, default: 'card' }, // card | divider
  showForum: { type: Boolean, default: true },
  pinned: { type: Boolean, default: false },
  /** 打开后定位到某一层（搜索命中、通知定位时用）。 */
  postId: { type: Number, default: undefined }
})

// 视频 / 图片流这类帖子没有标题，用摘要当标题
const title = computed(() => props.card.title || props.card.summary)
const time = computed(() => timeAgo(props.card.lastReplyTime))

// openThreadCard 会先把标题 / 所在吧登记进缓存（标签页要用），再导航
function open(options: { middle?: boolean; ctrl?: boolean; shift?: boolean } = {}) {
  openThreadCard(props.card, { ...options, postId: props.postId })
}
function side() {
  open({ middle: true })
}
function onClick(e: MouseEvent) {
  if ((e.target as Element).closest('button, .mgrid-item, a')) return
  open({ ctrl: e.ctrlKey || e.metaKey, shift: e.shiftKey })
}
function goForum() {
  rememberForum(props.card.forum)
  navigate({ view: 'bar', forumId: props.card.forum.id })
}
/** 点头像 / 名字进用户主页：Ctrl 点开新标签页，中键开到另一侧窗格。 */
function goUser(e: MouseEvent) {
  openUser(props.card.author.id, props.card.author.name, props.card.author.avatar, {
    ctrl: e.ctrlKey || e.metaKey,
    middle: e.button === 1
  })
}
function more(e: MouseEvent) {
  openCtx('thread', e, { id: props.card.id, title: title.value })
}
</script>

<template>
  <article
    class="post-card"
    :class="{ 'is-divider': layout === 'divider' }"
    data-ctx="thread"
    :data-id="card.id"
    :data-title="title"
    role="button"
    tabindex="0"
    @click="onClick"
    @auxclick.middle.prevent="side"
    @keydown.enter="open()"
  >
    <header class="pc-head">
      <button
        class="pc-who pc-user"
        type="button"
        title="查看用户"
        @click.stop="goUser"
        @auxclick.middle.prevent.stop="goUser"
      >
        <Avatar
          class="pc-avatar"
          :src="avatarUrl(card.author.avatar)"
          :name="card.author.name"
          :size="layout === 'divider' ? 28 : 34"
          :radius="17"
        />
        <div class="grow">
          <div class="pc-author">{{ card.author.name }}</div>
          <div class="pc-meta">
            <span>{{ time }}</span>
          </div>
        </div>
      </button>
      <span v-if="pinned" class="pc-pin"><Icon name="pinFilled" :size="13" />置顶</span>
      <a v-if="showForum" class="pc-forum" :title="`进入 ${card.forum.name}`" @click.stop="goForum">
        <Avatar
          v-if="card.forum.avatar"
          :src="card.forum.avatar"
          :name="card.forum.name"
          :size="16"
          :radius="4"
          style="vertical-align: -3px"
        />
        {{ card.forum.name }}
      </a>
    </header>

    <div class="pc-text">
      <h3 class="pc-title"><span v-if="card.isGood" class="badge badge-good pc-good">精</span>{{ title }}</h3>
      <p v-if="card.title" class="pc-excerpt">{{ card.summary }}</p>
    </div>

    <MediaGrid
      v-if="!settings.noImageMode"
      class="pc-media"
      :images="card.thumbnails"
      :full-images="card.originThumbnails"
      :compact="layout === 'divider'"
      fixed-thumb
    />

    <footer class="pc-foot" @click.stop @auxclick.stop>
      <span class="pc-stat"
        ><Icon name="comment" :size="14" /><span class="num">{{ formatCount(card.replyNum) }}</span></span
      >
      <span class="pc-stat"
        ><Icon name="thumb" :size="14" /><span class="num">{{ formatCount(card.agreeNum) }}</span></span
      >
      <span class="pc-stat"
        ><Icon name="eye" :size="14" /><span class="num">{{ formatCount(card.viewNum) }}</span></span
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
/* 作者区是个按钮：去掉按钮外观，保持原来的排版 */
.pc-user {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 0;
  border: 0;
  background: none;
  font: inherit;
  color: inherit;
  text-align: left;
  cursor: pointer;
}
.pc-user .grow {
  flex: 1;
  min-width: 0;
}
.pc-user:hover .pc-author {
  color: var(--accent);
}
</style>
