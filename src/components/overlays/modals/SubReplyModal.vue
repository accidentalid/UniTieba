<script setup lang="ts">
import { t } from '../../../lib/i18n.ts'
import { provide } from 'vue'
import { galleryKey, collectImages } from '../../../lib/gallery.ts'
/* 楼中楼面板：某一层楼里的全部回复（分页拉取），可在里面回复这一层或某条回复。 */
import { computed, nextTick, onMounted, ref, watch, type PropType } from 'vue'
import Icon from '../../ui/Icon.vue'
import Avatar from '../../ui/Avatar.vue'
import LevelBadge from '../../ui/LevelBadge.vue'
import RichContent from '../../post/RichContent.vue'
import LoadMore from '../../ui/LoadMore.vue'
import CaptchaChallenge from '../../thread/CaptchaChallenge.vue'
import EmoticonPicker from '../../thread/EmoticonPicker.vue'
import { call, errorMessage } from '../../../lib/api'
import {
  commands,
  type AgreeTarget,
  type Comment,
  type CommentPage,
  type ReplyInput,
  type ReplyTarget
} from '../../../bindings'
import { avatarUrl, formatCount, formatTime } from '../../../lib/format'
import { usePaged } from '../../../composables/usePaged'
import { usePost, type Posted } from '../../../composables/usePost'
import { session } from '../../../stores/session'
import { settings } from '../../../stores/settings.ts'
import { navigate, openUser } from '../../../stores/workspace.ts'
import { closeModal, toast } from '../../../stores/ui'
import { confirmKey } from '../../../lib/keyboard.ts'
import { useReplyDraft } from '../../../stores/replyDrafts.ts'

const props = defineProps({
  threadId: { type: Number, required: true },
  /** 楼层 pid。 */
  postId: { type: Number, required: true },
  floor: { type: Number, default: 0 },
  /** 楼层正文摘要（面板顶部引用）。 */
  excerpt: { type: String, default: '' },
  narrative: { type: Boolean, default: false },
  /** 打开后直接聚焦输入框。 */
  focus: { type: Boolean, default: false },
  /** 要高亮 / 滚过去的那条楼中楼（从楼层预览里点进来时）。 */
  highlightId: { type: Number, default: null },
  /** 用楼中楼 id 取到的目标附近回复，可能并非从第一页开始。 */
  context: { type: Object as PropType<CommentPage>, default: null },
  /** 发出一条回复后的回调。 */
  onPosted: { type: Function as PropType<() => void>, default: null }
})

/** 回复要带的吧 id / 吧名：楼中楼接口第 1 页会带回。 */
const forumId = ref(0)
const forumName = ref('')
const listEl = ref<HTMLElement | null>(null)
const inContext = ref(!!props.context?.comments.some((c) => c.id === props.highlightId))

const { items, paused, retryEmpty, loading, error, hasMore, loaded, loadMore, reload } = usePaged<
  CommentPage,
  Comment,
  number
>({
  manualOnEmpty: true,
  head: () => 1,
  fetch: async (page) => {
    const data =
      inContext.value && props.context
        ? props.context
        : await call(commands.getComments(props.threadId, props.postId, page, false, 'asc'))
    forumId.value = data.forum.id
    forumName.value = data.forum.name
    return data
  },
  // 第 1 页服务端回的 current_page 是 0，页码按自己请求的数往后推
  next: (page, cursor) => (!inContext.value && page.page.hasMore ? cursor + 1 : null),
  items: (page) => page.comments,
  key: (comment) => comment.id
})

const state = computed(() => {
  if (loading.value || !loaded.value) return 'loading'
  if (error.value) return 'error'
  return hasMore.value ? 'more' : 'end'
})

/** 叙事线：只看这条对话（互相回复的部分）；null 表示不过滤（没开叙事线，或这一层没有成对话的回复）。 */
const chain = computed(() => {
  if (!props.narrative) return null
  const replied = new Set(items.value.filter((c) => c.replyToUserId !== 0).map((c) => c.replyToUserId))
  const ids = new Set(items.value.filter((c) => c.replyToUserId !== 0 || replied.has(c.authorId)).map((c) => c.id))
  // 这一层没有成对话的回复：没什么可聚焦的，照常显示全部（否则会误报「还没有楼中楼回复」）
  return ids.size ? ids : null
})
// 要高亮的那条不在对话链里也要留着，否则从回复列表进来会找不到它
const shown = computed(() =>
  chain.value ? items.value.filter((c) => chain.value?.has(c.id) || c.id === props.highlightId) : items.value
)

provide(galleryKey, () => collectImages(shown.value, props.floor))

function name(comment: Comment): string {
  return comment.author.nickName || comment.author.userName
}

/** 点名字进用户主页（关掉面板再跳）。 */
function goUser(comment: Comment) {
  closeModal()
  openUser(comment.authorId, name(comment), comment.author.portrait)
}

/** 被回复者的名字；直接回复楼层或认不出来时为空串。 */
function replyTo(comment: Comment): string {
  if (comment.replyToUserId === 0) return ''
  const target = items.value.find((c) => c.author.userId === comment.replyToUserId)?.author
  return target ? target.nickName || target.userName : ''
}

function setComment(id: number, patch: Partial<Comment>): void {
  items.value = items.value.map((comment) => (comment.id === id ? { ...comment, ...patch } : comment))
}

async function like(comment: Comment) {
  if (!session.user) {
    toast(t('登录后才能点赞', 'Log in to like replies.'), { icon: 'info' })
    return
  }
  const on = !comment.hasAgree
  // 乐观更新：失败再回滚
  setComment(comment.id, { hasAgree: on, agree: comment.agree + (on ? 1 : -1) })
  try {
    const target: AgreeTarget = { comment: { threadId: props.threadId, postId: comment.id } }
    const result = await call(commands.agree(target, on ? 'like' : 'undo'))
    setComment(comment.id, { agree: result.score })
  } catch (err) {
    setComment(comment.id, { hasAgree: comment.hasAgree, agree: comment.agree })
    toast(errorMessage(err), { icon: 'info' })
  }
}

/* ---------- 回复 ---------- */
const replyingTo = ref<Comment | null>(null)
const { text, captureDraft } = useReplyDraft(() => `${props.threadId}:${props.postId}:${replyingTo.value?.id ?? 0}`)
let clearSubmitted: (() => void) | undefined
const composerInput = ref<HTMLInputElement | null>(null)
const { sending, challenge, send, answer, cancel } = usePost()

onMounted(() => {
  void reload()
  if (props.focus) nextTick(() => composerInput.value?.focus())
})

function showAll(): void {
  inContext.value = false
  void reload()
}

// 目标有时要等到后面的分页才出现。只有到达目标时定位，不打断之后的手动滚动。
const hasTarget = computed(() => props.highlightId != null && items.value.some((c) => c.id === props.highlightId))
watch(hasTarget, async (found) => {
  if (!found) return
  await nextTick()
  const el = listEl.value?.querySelector<HTMLElement>(`.sr[data-id="${props.highlightId}"]`)
  if (el) {
    el.scrollIntoView({ block: 'center' })
    el.classList.add('is-target')
  }
})

function reply(comment: Comment) {
  replyingTo.value = comment
  composerInput.value?.focus()
}

function replyInput(): ReplyInput {
  // 回复某条楼中楼 → 定向回复它；否则是回复这一层（进它的楼中楼）
  const to = replyingTo.value
  const target: ReplyTarget = to
    ? { subPost: { postId: props.postId, subPostId: to.id, replyUserId: to.authorId } }
    : { floor: { postId: props.postId, replyUserId: null } }
  return {
    forumId: forumId.value,
    forumName: forumName.value,
    threadId: props.threadId,
    target,
    content: text.value.trim()
  }
}

function finish(outcome: Posted): void {
  clearSubmitted?.()
  if (!text.value) replyingTo.value = null
  if (outcome.notice) toast(outcome.notice, { icon: 'info', duration: 4000 })
  showAll()
  props.onPosted?.()
}

async function submit() {
  if (!text.value.trim() || sending.value || challenge.value || !forumId.value) return
  const input = replyInput()
  clearSubmitted = captureDraft()
  let outcome: Posted | null
  try {
    outcome = await send((captcha) => call(commands.addPost(input, captcha)))
  } catch (err) {
    toast(errorMessage(err), { icon: 'info', duration: 4000 })
    return
  }
  // null：服务端要验证码，输入后重发
  if (outcome) finish(outcome)
}

function openLabSettings() {
  closeModal()
  navigate({ view: 'settings', section: 'lab' })
}

function insertEmoticon(code: string) {
  const el = composerInput.value
  if (!el) {
    text.value += code
    return
  }
  const start = el.selectionStart ?? text.value.length
  const end = el.selectionEnd ?? text.value.length
  text.value = text.value.slice(0, start) + code + text.value.slice(end)
  nextTick(() => {
    el.focus()
    const pos = start + code.length
    el.setSelectionRange(pos, pos)
  })
}

async function onCaptcha(code: string) {
  try {
    const outcome = await answer(code)
    if (outcome) finish(outcome)
    else toast(t('验证码不正确，请再试一次', 'Incorrect verification code. Try again.'), { icon: 'info' })
  } catch (err) {
    cancel()
    toast(errorMessage(err), { icon: 'info', duration: 4000 })
  }
}
</script>

<template>
  <div class="modal-body">
    <div class="sr-floor">
      <span class="muted">#{{ floor }} · {{ t('楼中楼', 'Nested replies') }}</span>
      <div class="sr-quote">{{ excerpt }}</div>
    </div>
    <div v-if="chain" class="sr-note">
      <Icon name="spark" :size="14" />{{
        t(
          '已聚焦这条对话叙事线（高亮为互相回复的部分）',
          'Showing this conversation. Replies between participants are highlighted.'
        )
      }}
    </div>
    <div v-if="inContext" class="sr-note">
      {{ t('目标回复及上下文', 'Reply in context') }}
      <button class="btn btn-ghost btn-xs" type="button" @click="showAll">
        {{ t('查看本层全部回复', 'Show all replies') }}
      </button>
    </div>
    <div v-else-if="highlightId && !hasTarget && state === 'end'" class="sr-note">
      {{ t('本层返回的回复中未找到目标', 'The requested reply was not found.') }}
    </div>

    <div ref="listEl" class="sr-list">
      <div
        v-for="c in shown"
        :key="c.id"
        class="sr"
        :data-id="c.id"
        :class="{ 'is-chain': narrative && c.replyToUserId !== 0 }"
      >
        <Avatar :src="avatarUrl(c.author.portrait)" :name="name(c)" :size="26" :radius="13" />
        <div class="grow">
          <div class="sr-head">
            <b
              :class="{ op: c.isThreadAuthor }"
              class="sr-author"
              role="button"
              tabindex="0"
              :title="t('查看用户', 'View profile')"
              @click="goUser(c)"
              >{{ name(c) }}</b
            >
            <LevelBadge :level="c.author.level" :show-title="false" />
            <span v-if="c.isThreadAuthor" class="badge badge-op">{{ t('楼主', 'OP') }}</span>
            <span class="muted">{{ formatTime(c.createTime) }}</span>
            <button
              v-if="settings.labPosting"
              class="sr-reply"
              type="button"
              :disabled="sending || !!challenge"
              @click="reply(c)"
            >
              {{ t('回复', 'Reply') }}
            </button>
          </div>
          <div v-if="replyTo(c)" class="sr-to">
            {{ t('回复', 'Replying to') }} <b>{{ replyTo(c) }}</b>
          </div>
          <RichContent class="sr-text" :contents="c.contents" :owner="c.id" />
          <button class="sr-like" :class="{ 'is-on': c.hasAgree }" type="button" @click="like(c)">
            <Icon :name="c.hasAgree ? 'thumbFilled' : 'thumb'" :size="13" /><span class="num">{{
              formatCount(c.agree)
            }}</span>
          </button>
        </div>
      </div>

      <div v-if="paused" class="sr-state">
        {{ t('本页没有新回复', 'No new replies on this page') }}
        <button class="btn btn-sm" type="button" @click="retryEmpty">{{ t('重试本页', 'Retry page') }}</button><button
          class="btn btn-sm"
          type="button"
          @click="loadMore"
        >
          {{ t('继续加载下一页', 'Next page') }}
        </button>
      </div>
      <LoadMore v-else-if="shown.length && !inContext" :state="state" @more="loadMore" @retry="loadMore">
        <template #error>{{ error }}</template>
      </LoadMore>
      <div v-else-if="state === 'loading'" class="sr-state">
        <span class="spinner"></span>{{ t('加载中…', 'Loading…') }}
      </div>
      <div v-else-if="state === 'error'" class="sr-state">
        {{ error }}
        <button class="btn btn-ghost btn-xs" type="button" @click="loadMore">{{ t('重试', 'Retry') }}</button>
      </div>
      <div v-else-if="!shown.length" class="sr-state">{{ t('还没有楼中楼回复', 'No replies yet') }}</div>
    </div>

    <div v-if="session.user && settings.labPosting" class="sr-composer">
      <div v-if="replyingTo" class="sr-to-tag">
        {{ t('回复', 'Replying to') }} <b>{{ name(replyingTo) }}</b>
        <button
          class="icon-btn icon-btn-sm"
          type="button"
          :disabled="sending || !!challenge"
          @click="replyingTo = null"
        >
          <Icon name="closeSm" :size="12" />
        </button>
      </div>
      <div class="input">
        <EmoticonPicker @select="insertEmoticon" />
        <input
          ref="composerInput"
          v-model="text"
          :placeholder="t('写下你的回复…', 'Write a reply…')"
          @keydown.ctrl.enter="confirmKey($event, submit)"
        />
        <button
          class="btn btn-primary btn-sm"
          type="button"
          :title="t('回复 (Ctrl+Enter)', 'Reply (Ctrl+Enter)')"
          :disabled="!text.trim() || sending || !!challenge || !forumId"
          @click="submit"
        >
          <Icon name="send" :size="14" />{{ t('回复', 'Reply') }}
        </button>
      </div>
      <small class="muted"
        >{{
          settings.incognito
            ? t('仅本次会话保留文字', 'Draft kept for this session only')
            : t('文字草稿保存在本机', 'Draft saved on this device')
        }}
        · {{ t('Ctrl+Enter 发送', 'Ctrl+Enter to send') }}</small
      >
      <CaptchaChallenge v-if="challenge" :challenge="challenge" @submit="onCaptcha" @cancel="cancel" />
    </div>
    <div v-else-if="session.user" class="sr-guest">
      {{ t('发帖与回帖属于实验室功能 ·', 'Posting and replies are in Labs ·') }}
      <button class="sr-lab-link" type="button" @click="openLabSettings">
        {{ t('前往设置开启', 'Enable in Settings') }}
      </button>
    </div>
    <div v-else class="sr-guest">{{ t('登录后才能回复', 'Log in to reply.') }}</div>
  </div>
</template>

<style scoped>
.sr-floor {
  padding: 10px 12px;
  border-radius: var(--radius-md);
  background: var(--bg-sunken);
}
.sr-quote {
  margin-top: 4px;
  font-size: var(--fs-sm);
  color: var(--text-2);
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}
.muted {
  color: var(--text-3);
  font-size: var(--fs-xs);
}
.grow {
  flex: 1;
  min-width: 0;
}
.sr-note {
  display: flex;
  align-items: center;
  gap: 6px;
  margin: 12px 0 4px;
  font-size: var(--fs-xs);
  color: var(--accent);
}
.sr-list {
  display: flex;
  flex-direction: column;
  gap: 2px;
  max-height: 46vh;
  overflow: auto;
  padding: 4px 0;
}
.sr {
  display: flex;
  gap: 10px;
  padding: 8px 10px;
  border-radius: var(--radius-sm);
}
.sr:hover {
  background: var(--bg-subtle);
}
.sr.is-chain {
  background: var(--accent-soft);
}

.sr-head {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: var(--fs-sm);
}
.sr-head .op {
  color: var(--accent);
}
.sr-author {
  cursor: pointer;
}
.sr-author:hover {
  text-decoration: underline;
}
.sr-reply {
  margin-left: auto;
  font-size: var(--fs-xs);
  color: var(--text-3);
}
.sr-reply:hover {
  color: var(--accent);
}
.sr-to {
  font-size: var(--fs-xs);
  color: var(--text-3);
  margin-top: 2px;
}
.sr-to b {
  color: var(--text-2);
  font-weight: 500;
}
.sr-text {
  font-size: var(--fs-sm);
  line-height: 1.6;
  margin-top: 2px;
}
.sr-like {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  margin-top: 4px;
  font-size: var(--fs-2xs);
  color: var(--text-3);
}
.sr-like.is-on {
  color: var(--accent);
}
.sr-state {
  padding: 18px;
  text-align: center;
  font-size: var(--fs-xs);
  color: var(--text-3);
}
.sr-composer {
  margin-top: 10px;
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.sr-guest {
  margin-top: 10px;
  text-align: center;
  font-size: var(--fs-xs);
  color: var(--text-3);
}
.sr-lab-link {
  color: var(--accent);
  font-weight: 500;
}
.sr-lab-link:hover {
  text-decoration: underline;
}
.sr-to-tag {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  align-self: flex-start;
  padding: 2px 4px 2px 8px;
  border-radius: var(--radius-pill);
  background: var(--accent-soft);
  color: var(--accent);
  font-size: var(--fs-xs);
}
</style>
