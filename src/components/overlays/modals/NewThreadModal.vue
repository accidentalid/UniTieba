<script setup lang="ts">
/* 发新帖弹窗：标题 + 正文 + 图片，发出后跳到新帖。
 * 请求字段由后端 createThread 照搬 TiebaDesktop add_thread；这里只收标题、正文和图
 * （求助贴 / 主页隐藏 / 分区 / 内容声明这些开关第一版不做，按默认值发）。 */
import { computed, nextTick, onMounted, ref } from 'vue'
import Icon from '../../ui/Icon.vue'
import CaptchaChallenge from '../../thread/CaptchaChallenge.vue'
import ImagePicker from '../../thread/ImagePicker.vue'
import { call, errorMessage } from '../../../lib/api'
import { commands } from '../../../bindings'
import { useImages } from '../../../composables/useImages'
import { usePost, type Posted } from '../../../composables/usePost'
import { markForumFresh, rememberThread } from '../../../stores/library'
import { closeModal, toast } from '../../../stores/ui'
import { openThread } from '../../../stores/workspace.ts'

const props = defineProps<{
  forumId: number
  forumName: string
}>()

/** 标题长度上限（贴吧网页版是 31 个字符）。 */
const TITLE_MAX = 31
const BODY_MAX = 20000

const title = ref('')
const body = ref('')
const titleInput = ref<HTMLInputElement | null>(null)
const { images, uploading, addFiles, remove, contentWithImages } = useImages(() => props.forumName)
const { sending, challenge, send, answer, cancel } = usePost()

const canSend = computed(
  () => (!!title.value.trim() || !!body.value.trim() || images.value.length > 0) && !sending.value && !uploading.value
)

onMounted(() => nextTick(() => titleInput.value?.focus()))

function finish(outcome: Posted): void {
  closeModal()
  rememberThread(outcome.threadId, title.value.trim(), props.forumId)
  // 让打开着的这个吧的吧页在重新显示时刷新列表
  markForumFresh(props.forumId)
  if (outcome.notice) toast(outcome.notice, { icon: 'info', duration: 4000 })
  else toast('发布成功', { icon: 'checkCircle' })
  openThread(outcome.threadId)
}

async function publish(): Promise<void> {
  if (!canSend.value) return
  const content = contentWithImages(body.value.trim())
  let outcome: Posted | null
  try {
    outcome = await send((captcha) =>
      call(
        commands.createThread(
          {
            forumId: props.forumId,
            forumName: props.forumName,
            title: title.value.trim(),
            content,
            isQuestion: false,
            hideInHomepage: false,
            contentStatement: '',
            tab: null
          },
          captcha
        )
      )
    )
  } catch (err) {
    toast(errorMessage(err), { icon: 'info', duration: 4000 })
    return
  }
  // null：服务端要验证码，输入后重发
  if (outcome) finish(outcome)
}

/** 用户输完验证码：带答案把刚才那次提交重发。 */
async function onCaptcha(code: string): Promise<void> {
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
  <div class="modal-body np">
    <div class="np-forum">
      <Icon name="navForums" :size="16" />发布到：<b>{{ forumName }}吧</b>
    </div>
    <input
      ref="titleInput"
      v-model="title"
      class="np-title selectable"
      :maxlength="TITLE_MAX"
      placeholder="标题（最多 31 字）"
    />
    <textarea
      v-model="body"
      class="np-body selectable"
      rows="8"
      :maxlength="BODY_MAX"
      placeholder="分享你的想法…（Ctrl+Enter 发布）"
      @keydown.ctrl.enter="publish"
    ></textarea>
    <div class="np-count">{{ body.length }} / {{ BODY_MAX }}</div>
    <ImagePicker :images="images" :uploading="uploading" @picked="addFiles" @remove="remove" />

    <div class="np-foot">
      <span class="np-hint">发布即表示同意吧规与社区规范</span>
      <button class="btn" type="button" :disabled="sending" @click="closeModal()">取消</button>
      <button class="btn btn-primary" type="button" :disabled="!canSend" @click="publish">
        <span v-if="sending" class="np-spinner" /><Icon v-else name="send" :size="15" />{{
          sending ? '发布中…' : '发布'
        }}
      </button>
    </div>
    <CaptchaChallenge v-if="challenge" :challenge="challenge" @submit="onCaptcha" @cancel="cancel" />
  </div>
</template>

<style scoped>
.np-forum {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: var(--fs-xs);
  color: var(--text-3);
}
.np-forum b {
  color: var(--text-1);
  font-weight: 600;
}
.np-title {
  width: 100%;
  margin-top: 10px;
  padding: 9px 12px;
  border: 0;
  border-radius: var(--radius-sm);
  box-shadow: 0 0 0 1px var(--stroke);
  background: var(--bg-sunken);
  font-size: var(--fs-md);
  font-weight: 600;
  color: var(--text-1);
}
.np-title:focus {
  outline: 0;
  box-shadow: 0 0 0 1px var(--accent-border);
}
.np-body {
  width: 100%;
  margin-top: 8px;
  padding: 10px 12px;
  border: 0;
  border-radius: var(--radius-sm);
  box-shadow: 0 0 0 1px var(--stroke);
  background: var(--bg-sunken);
  font-size: var(--fs-sm);
  line-height: 1.6;
  color: var(--text-1);
  resize: vertical;
  min-height: 180px;
}
.np-body:focus {
  outline: 0;
  box-shadow: 0 0 0 1px var(--accent-border);
}
.np-count {
  margin-top: 4px;
  font-size: var(--fs-2xs);
  color: var(--text-3);
  text-align: right;
}
.np-foot {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-top: 10px;
}
.np-hint {
  flex: 1;
  font-size: var(--fs-2xs);
  color: var(--text-3);
}
/* 按钮里的加载圈：只转这个小圈，按钮本身不动 */
.np-spinner {
  width: 14px;
  height: 14px;
  border-radius: 50%;
  border: 2px solid currentColor;
  border-right-color: transparent;
  animation: spin 0.7s linear infinite;
}
</style>
