<script setup lang="ts">
import { t } from '../../lib/i18n.ts'
/* 帖子页的一层楼。单独成组件：点赞之类的局部更新只重渲染这一层。 */
import { computed, type PropType } from 'vue'
import Icon from '../ui/Icon.vue'
import Avatar from '../ui/Avatar.vue'
import LevelBadge from '../ui/LevelBadge.vue'
import RichContent from '../post/RichContent.vue'
import type { Comment, Post } from '../../bindings'
import type { SubReplyOptions } from '../../lib/models'
import { avatarUrl, formatCount, formatTime } from '../../lib/format'
import { openUser } from '../../stores/workspace.ts'
import { settings } from '../../stores/settings.ts'

interface SubRow {
  comment: Comment
  avatar: string
  author: string
  isOp: boolean
  /** 被回复者的名字；直接回复楼层或认不出来时为空串。 */
  replyTo: string
  isChain: boolean
}

const props = defineProps({
  post: { type: Object as PropType<Post>, required: true },
  highlight: { type: String, default: '' },
  mine: { type: Boolean, default: false },
  noImg: { type: Boolean, default: false },
  narrative: { type: Boolean, default: false },
  expanded: { type: Boolean, default: false },
  /** 作为主楼并入帖子页头：页头已经有作者和时间，这里只留正文、楼中楼和操作。 */
  opBlock: { type: Boolean, default: false }
})
const emit = defineEmits<{ like: []; openSubs: [options: SubReplyOptions]; expand: []; report: [] }>()

const author = computed(() => props.post.author.nickName || props.post.author.userName)
const sub = computed(() => {
  const time = formatTime(props.post.createTime)
  const ip = settings.showUserId ? props.post.author.ipAddress : ''
  return ip ? `${time} · IP ${ip}` : time
})

/** 这层楼里互相回复的楼中楼（叙事线高亮的部分）。 */
const chain = computed(() => {
  const replied = new Set(props.post.comments.filter((c) => c.replyToUserId !== 0).map((c) => c.replyToUserId))
  return props.post.comments.filter((c) => c.replyToUserId !== 0 || replied.has(c.authorId))
})

const rows = computed<SubRow[]>(() => {
  // 默认只带前 3 条；开了叙事线且成链时先显示对话链
  const source = props.expanded
    ? props.post.comments
    : props.narrative && chain.value.length >= 2
      ? chain.value
      : props.post.comments.slice(0, 3)
  const chainIds = new Set(chain.value.map((c) => c.id))
  return source.map((comment) => {
    // 被回复的人：要么是这一层的作者，要么在同层的楼中楼里
    const target =
      comment.replyToUserId === props.post.authorId
        ? props.post.author
        : props.post.comments.find((c) => c.author.userId === comment.replyToUserId)?.author
    return {
      comment,
      avatar: avatarUrl(comment.author.portrait),
      author: comment.author.nickName || comment.author.userName,
      isOp: comment.isThreadAuthor,
      replyTo: comment.replyToUserId === 0 || !target ? '' : target.nickName || target.userName,
      isChain: chainIds.has(comment.id)
    }
  })
})

// 楼中楼是随楼层下发的预览（不是全部）：折叠时还能展开预览，预览之外的去楼中楼面板看
const folded = computed(() => !props.expanded && rows.value.length < props.post.comments.length)
const beyondPreview = computed(() => props.post.replyNum > props.post.comments.length)
const showChainButton = computed(() => !props.expanded && props.narrative && chain.value.length >= 2)

/** 点头像 / 名字进用户主页：Ctrl 点开新标签页，中键开到另一侧窗格。 */
function goUser(e: MouseEvent): void {
  openUser(props.post.authorId, author.value, props.post.author.portrait, {
    ctrl: e.ctrlKey || e.metaKey,
    middle: e.button === 1
  })
}
function goUserByKey(): void {
  openUser(props.post.authorId, author.value, props.post.author.portrait)
}
</script>

<template>
  <article
    :id="`floor-${post.id}`"
    :data-floor="post.floor"
    class="floor"
    :class="{ 'is-op': post.isThreadAuthor, 'is-me': mine, 'is-op-block': opBlock }"
  >
    <div
      v-if="!opBlock"
      class="fl-avatar"
      role="button"
      tabindex="0"
      :title="t('查看用户', 'View profile')"
      @click.stop="goUser"
      @auxclick.middle.prevent.stop="goUser"
      @keydown.enter.stop="goUserByKey"
    >
      <Avatar :src="avatarUrl(post.author.portrait)" :name="author" :size="42" :radius="21" />
    </div>
    <div class="fl-body">
      <header v-if="!opBlock" class="fl-head">
        <span
          class="fl-author"
          :class="{ op: post.isThreadAuthor }"
          role="button"
          tabindex="0"
          :title="t('查看用户', 'View profile')"
          @click.stop="goUser"
          @auxclick.middle.prevent.stop="goUser"
          @keydown.enter.stop="goUserByKey"
          >{{ author }}</span
        >
        <LevelBadge :level="post.author.level" :show-title="false" />
        <span v-if="post.isThreadAuthor" class="badge badge-op">{{ t('楼主', 'OP') }}</span>
        <span v-if="mine" class="badge badge-new">{{ t('我', 'Me') }}</span>
        <span class="fl-num num">#{{ post.floor }}</span>
      </header>
      <div v-if="!opBlock" class="fl-sub">{{ sub }}</div>

      <RichContent
        class="fl-text"
        :contents="post.contents"
        :owner="post.id"
        :highlight="highlight"
        :no-image="noImg"
      />
      <p v-if="post.sign" class="fl-sign">{{ post.sign }}</p>

      <div v-if="rows.length" class="fl-subposts">
        <button
          v-for="row in rows"
          :key="row.comment.id"
          class="sp"
          :class="{ 'is-chain': narrative && row.isChain }"
          type="button"
          @click="emit('openSubs', { comment: row.comment, narrative, focus: false })"
        >
          <Avatar :src="row.avatar" :name="row.author" :size="20" :radius="10" />
          <span class="selectable">
            <b :class="{ op: row.isOp }">{{ row.author }}</b>
            <span v-if="row.replyTo" class="to"
              >{{ t('回复', ' replied to') }} <b>{{ row.replyTo }}</b></span
            >{{ t('：', ': ') }}{{ row.comment.text }}
          </span>
        </button>
        <div v-if="folded || showChainButton || (expanded && beyondPreview)" class="sp-foot">
          <button v-if="folded" class="sp-more" type="button" @click="emit('expand')">
            <Icon name="messageThread" :size="14" />{{ t('展开这层的回复', 'Show replies') }}
          </button>
          <button
            v-else-if="expanded && beyondPreview"
            class="sp-more"
            type="button"
            @click="emit('openSubs', { comment: null, narrative, focus: false })"
          >
            <Icon name="messageThread" :size="14" />{{
              t(`在楼中楼里查看全部 ${formatCount(post.replyNum)} 条`, `View all ${formatCount(post.replyNum)} replies`)
            }}
          </button>
          <button
            v-if="showChainButton"
            class="sp-more"
            type="button"
            @click="emit('openSubs', { comment: null, narrative: true, focus: false })"
          >
            <Icon name="spark" :size="14" />{{ t('只看这条对话', 'Show this conversation only') }}
          </button>
        </div>
      </div>

      <footer class="fl-actions">
        <button class="fl-act" :class="{ 'is-on': post.hasAgree }" type="button" @click="emit('like')">
          <Icon :name="post.hasAgree ? 'thumbFilled' : 'thumb'" :size="14" /><span class="num">{{
            formatCount(post.agree)
          }}</span>
        </button>
        <button class="fl-act" type="button" @click="emit('openSubs', { comment: null, narrative, focus: true })">
          <Icon name="reply" :size="14" />{{ t('回复', 'Reply') }}
        </button>
        <button
          v-if="post.replyNum"
          class="fl-act"
          type="button"
          @click="emit('openSubs', { comment: null, narrative, focus: false })"
        >
          <Icon name="subposts" :size="14" /><span class="num">{{ formatCount(post.replyNum) }}</span>
        </button>
        <button
          class="fl-act fl-report"
          type="button"
          :title="t('举报这一层', 'Report this post')"
          @click="emit('report')"
        >
          <Icon name="flag" :size="14" />{{ t('举报', 'Report') }}
        </button>
      </footer>
    </div>
  </article>
</template>

<style scoped>
.fl-sign {
  margin-top: 6px;
  font-size: var(--fs-2xs);
  color: var(--text-4);
}
.fl-report {
  margin-left: auto;
  opacity: 0.7;
}
.fl-report:hover {
  opacity: 1;
}
</style>
