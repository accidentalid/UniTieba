<script setup lang="ts">
/* 帖子页底部的回复框：回复主题（在末楼之后新增一层），可带图。 */
import { nextTick, ref } from 'vue'
import Icon from '../ui/Icon.vue'
import CaptchaChallenge from './CaptchaChallenge.vue'
import ImagePicker from './ImagePicker.vue'
import { call, errorMessage } from '../../lib/api'
import { commands } from '../../bindings'
import { avatarUrl } from '../../lib/format'
import { useImages } from '../../composables/useImages'
import { usePost, type Posted } from '../../composables/usePost'
import { session } from '../../stores/session'
import { openModal, toast } from '../../stores/ui'

const props = defineProps({
  threadId: { type: Number, required: true },
  forumId: { type: Number, required: true },
  forumName: { type: String, required: true }
})
const emit = defineEmits<{ sent: [postId: number] }>()

const text = ref('')
const focus = ref(false)
const input = ref<HTMLTextAreaElement | null>(null)
const { images, uploading, addFiles, remove, clear, contentWithImages } = useImages(() => props.forumName)
const { sending, challenge, send, answer, cancel } = usePost()

function autoGrow() {
  const el = input.value
  if (!el) return
  el.style.height = 'auto'
  el.style.height = Math.min(220, el.scrollHeight) + 'px'
}

function onBlur() {
  setTimeout(() => (focus.value = !!text.value.trim() || images.value.length > 0), 120)
}

function reset() {
  text.value = ''
  clear()
  nextTick(autoGrow)
}

async function submit() {
  const body = text.value.trim()
  if ((!body && !images.value.length) || sending.value || uploading.value) return
  const content = contentWithImages(body)
  let outcome: Posted | null
  try {
    outcome = await send((captcha) =>
      call(
        commands.addPost(
          { forumId: props.forumId, forumName: props.forumName, threadId: props.threadId, target: 'thread', content },
          captcha
        )
      )
    )
  } catch (err) {
    toast(errorMessage(err), { icon: 'info', duration: 4000 })
    return
  }
  // null：服务端要验证码，输入后重发
  if (!outcome) return
  reset()
  if (outcome.notice) toast(outcome.notice, { icon: 'info', duration: 4000 })
  emit('sent', outcome.postId)
}

/** 用户输完验证码：带答案把刚才那次提交重发。 */
async function onCaptcha(code: string) {
  try {
    const outcome = await answer(code)
    if (outcome) {
      reset()
      emit('sent', outcome.postId)
    } else {
      toast('验证码不正确，请再试一次', { icon: 'info' })
    }
  } catch (err) {
    cancel()
    toast(errorMessage(err), { icon: 'info', duration: 4000 })
  }
}
</script>

<template>
  <div v-if="!session.user" class="composer composer-guest">
    <Icon name="user" :size="18" />
    <span class="grow">登录后参与回复</span>
    <button class="btn btn-primary btn-sm" type="button" @click="openModal('login')">登录</button>
  </div>

  <div v-else class="composer" :class="{ 'is-focus': focus || text || images.length }" @click.prevent="">
    <div class="row">
      <img class="avatar" :src="avatarUrl(session.user.portrait)" alt="" style="width: 34px; height: 34px" />
      <textarea
        ref="input"
        v-model="text"
        rows="1"
        class="composer-input selectable"
        :placeholder="focus ? '写下你的回复… (Ctrl+Enter 发送)' : '写下你的回复…'"
        @focus="focus = true"
        @blur="onBlur"
        @input="autoGrow"
        @keydown.ctrl.enter="submit"
      ></textarea>
      <button
        class="btn btn-primary btn-sm send"
        type="button"
        :disabled="(!text.trim() && !images.length) || sending || uploading"
        @click="submit"
      >
        <span v-if="sending || uploading" class="btn-spinner" /><Icon v-else name="send" :size="14" />{{
          uploading ? '上传中…' : sending ? '发送中…' : '回复'
        }}
      </button>
    </div>
    <ImagePicker
      v-if="focus || images.length"
      :images="images"
      :uploading="uploading"
      @picked="addFiles"
      @remove="remove"
    >
      <span class="grow" />
      <span class="hint"><Icon name="shieldCheck" :size="14" />文明发言，共同维护良好讨论氛围</span>
    </ImagePicker>
    <CaptchaChallenge v-if="challenge" :challenge="challenge" @submit="onCaptcha" @cancel="cancel" />
  </div>
</template>

<style scoped>
.composer {
  margin-top: 16px;
  padding: 10px 12px;
  border-radius: var(--radius-md);
  background: var(--bg-sunken);
  transition:
    background var(--dur-1),
    box-shadow var(--dur-1);
}
.composer.is-focus {
  background: var(--bg-surface);
  box-shadow:
    0 0 0 1px var(--accent-border),
    var(--shadow-sm);
}
.composer-guest {
  display: flex;
  align-items: center;
  gap: 10px;
  color: var(--text-3);
  font-size: var(--fs-sm);
}
.row {
  display: flex;
  align-items: flex-end;
  gap: 10px;
}
.composer-input {
  flex: 1;
  min-height: 34px;
  max-height: 220px;
  padding: 7px 0 0;
  border: 0;
  outline: 0;
  resize: none;
  background: transparent;
  font-size: var(--fs-sm);
  line-height: 1.6;
  color: var(--text-1);
}
.composer-input::placeholder {
  color: var(--text-3);
}
.send {
  flex-shrink: 0;
}
.grow {
  flex: 1;
}
.hint {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  font-size: var(--fs-2xs);
  color: var(--text-3);
}
/* 按钮里的加载圈：只转这个小圈，按钮本身不动 */
.btn-spinner {
  width: 14px;
  height: 14px;
  border-radius: 50%;
  border: 2px solid currentColor;
  border-right-color: transparent;
  animation: spin 0.7s linear infinite;
}
</style>
