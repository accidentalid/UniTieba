<script setup lang="ts">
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
  type CaptchaAnswer,
  type Comment,
  type CommentPage,
  type PostOutcome,
  type ReplyTarget
} from '../../../bindings'
import { avatarUrl, formatCount, formatTime } from '../../../lib/format'
import { usePaged } from '../../../composables/usePaged'
import { usePost, type Posted } from '../../../composables/usePost'
import { session } from '../../../stores/session'
import { settings } from '../../../stores/settings.ts'
import { navigate, openUser } from '../../../stores/workspace.ts'
import { closeModal, toast } from '../../../stores/ui'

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
  /** 发出一条回复后的回调。 */
  onPosted: { type: Function as PropType<() => void>, default: null }
})

/** 回复要带的吧 id / 吧名：楼中楼接口第 1 页会带回。 */
const forumId = ref(0)
const forumName = ref('')
const listEl = ref<HTMLElement | null>(null)

const { items, loading, error, hasMore, loaded, loadMore, reload } = usePaged<CommentPage, Comment, number>({
  head: () => 1,
  // isComment=false：pid 是楼层，取这一层的楼中楼
  fetch: async (page) => {
    const data = await call(commands.getComments(props.threadId, props.postId, page, false, 'asc'))
    forumId.value = data.forum.id
    forumName.value = data.forum.name
    return data
  },
  // 第 1 页服务端回的 current_page 是 0，页码按自己请求的数往后推
  next: (page, cursor) => (page.page.hasMore ? cursor + 1 : null),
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
    toast('登录后才能点赞', { icon: 'info' })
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
const text = ref('')
const composerInput = ref<HTMLInputElement | null>(null)
const { sending, challenge, send, answer, cancel } = usePost()

onMounted(() => {
  void reload()
  if (props.focus) nextTick(() => composerInput.value?.focus())
})

// 从楼层预览里点了某条楼中楼进来：滚到它并高亮
watch(loaded, async (done) => {
  if (!done || props.highlightId === null) return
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

function request(captcha: CaptchaAnswer | null): Promise<PostOutcome> {
  // 回复某条楼中楼 → 定向回复它；否则是回复这一层（进它的楼中楼）
  const to = replyingTo.value
  const target: ReplyTarget = to
    ? { subPost: { postId: props.postId, subPostId: to.id, replyUserId: to.authorId } }
    : { floor: { postId: props.postId, replyUserId: null } }
  return call(
    commands.addPost(
      {
        forumId: forumId.value,
        forumName: forumName.value,
        threadId: props.threadId,
        target,
        content: text.value.trim()
      },
      captcha
    )
  )
}

function finish(outcome: Posted): void {
  text.value = ''
  replyingTo.value = null
  if (outcome.notice) toast(outcome.notice, { icon: 'info', duration: 4000 })
  void reload()
  props.onPosted?.()
}

async function submit() {
  if (!text.value.trim() || sending.value) return
  let outcome: Posted | null
  try {
    outcome = await send(request)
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
    else toast('验证码不正确，请再试一次', { icon: 'info' })
  } catch (err) {
    cancel()
    toast(errorMessage(err), { icon: 'info', duration: 4000 })
  }
}
</script>

<template>
  <div class="modal-body">
    <div class="sr-floor">
      <span class="muted">#{{ floor }} · 楼中楼</span>
      <div class="sr-quote">{{ excerpt }}</div>
    </div>
    <div v-if="chain" class="sr-note"><Icon name="spark" :size="14" />已聚焦这条对话叙事线（高亮为互相回复的部分）</div>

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
              title="查看用户"
              @click="goUser(c)"
              >{{ name(c) }}</b
            >
            <LevelBadge :level="c.author.level" :show-title="false" />
            <span v-if="c.isThreadAuthor" class="badge badge-op">楼主</span>
            <span class="muted">{{ formatTime(c.createTime) }}</span>
            <button v-if="settings.labPosting" class="sr-reply" type="button" @click="reply(c)">回复</button>
          </div>
          <div v-if="replyTo(c)" class="sr-to">
            回复 <b>{{ replyTo(c) }}</b>
          </div>
          <RichContent class="sr-text" :contents="c.contents" />
          <button class="sr-like" :class="{ 'is-on': c.hasAgree }" type="button" @click="like(c)">
            <Icon :name="c.hasAgree ? 'thumbFilled' : 'thumb'" :size="13" /><span class="num">{{
              formatCount(c.agree)
            }}</span>
          </button>
        </div>
      </div>

      <LoadMore v-if="shown.length" :state="state" @more="loadMore" @retry="loadMore">
        <template #error>{{ error }}</template>
      </LoadMore>
      <div v-else-if="state === 'loading'" class="sr-state"><span class="spinner"></span>加载中…</div>
      <div v-else-if="state === 'error'" class="sr-state">
        {{ error }}
        <button class="btn btn-ghost btn-xs" type="button" @click="loadMore">重试</button>
      </div>
      <div v-else class="sr-state">还没有楼中楼回复</div>
    </div>

    <div v-if="session.user && settings.labPosting" class="sr-composer">
      <div v-if="replyingTo" class="sr-to-tag">
        回复 <b>{{ name(replyingTo) }}</b>
        <button class="icon-btn icon-btn-sm" type="button" @click="replyingTo = null">
          <Icon name="closeSm" :size="12" />
        </button>
      </div>
      <div class="input">
        <EmoticonPicker @select="insertEmoticon" />
        <input ref="composerInput" v-model="text" placeholder="写下你的回复…" @keydown.enter="submit" />
        <button class="btn btn-primary btn-sm" type="button" :disabled="!text.trim() || sending" @click="submit">
          <Icon name="send" :size="14" />回复
        </button>
      </div>
      <CaptchaChallenge v-if="challenge" :challenge="challenge" @submit="onCaptcha" @cancel="cancel" />
    </div>
    <div v-else-if="session.user" class="sr-guest">
      发帖与回帖属于实验室功能 ·
      <button class="sr-lab-link" type="button" @click="openLabSettings">前往设置开启</button>
    </div>
    <div v-else class="sr-guest">登录后才能回复</div>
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
.sr.is-target {
  box-shadow: inset 0 0 0 1px var(--accent-border);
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
