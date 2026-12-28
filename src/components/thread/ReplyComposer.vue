<script setup lang="ts">
import { t } from '../../lib/i18n.ts'
/* 帖子页浮动底部回复框：回复主题（在末楼之后新增一层），可带图。 */
import { computed, nextTick, onMounted, ref, watch } from 'vue'
import Icon from '../ui/Icon.vue'
import Avatar from '../ui/Avatar.vue'
import CaptchaChallenge from './CaptchaChallenge.vue'
import ImagePicker from './ImagePicker.vue'
import EmoticonPicker from './EmoticonPicker.vue'
import { call, errorMessage } from '../../lib/api'
import { commands } from '../../bindings'
import { avatarUrl } from '../../lib/format'
import { imagesFromDataTransfer, useImages } from '../../composables/useImages'
import { usePost, type Posted } from '../../composables/usePost'
import { session } from '../../stores/session'
import { openModal, toast } from '../../stores/ui'
import { confirmKey, isImeKey } from '../../lib/keyboard.ts'
import { useReplyDraft } from '../../stores/replyDrafts.ts'
import { settings } from '../../stores/settings.ts'

const props = defineProps({
  threadId: { type: Number, required: true },
  forumId: { type: Number, required: true },
  forumName: { type: String, required: true },
  floating: { type: Boolean, default: false }
})
const emit = defineEmits<{ sent: [postId: number]; engagedChange: [engaged: boolean] }>()

const { text, captureDraft } = useReplyDraft(() => String(props.threadId))
const focused = ref(false)
const emoOpen = ref(false)
const composerEl = ref<HTMLElement | null>(null)
const input = ref<HTMLTextAreaElement | null>(null)
const { images, uploading, saveOrigin, watermark, addFiles, remove, clear, contentWithImages } = useImages(
  () => props.forumName
)
const { sending, challenge, send, answer, cancel } = usePost()

const engaged = computed(
  () =>
    focused.value ||
    emoOpen.value ||
    uploading.value ||
    Boolean(challenge.value) ||
    Boolean(text.value.trim()) ||
    images.value.length > 0
)

watch(engaged, (val) => emit('engagedChange', val), { immediate: true })

function insertEmoticon(code: string) {
  const el = input.value
  focused.value = true
  if (!el) {
    text.value += code
    return
  }
  const start = el.selectionStart ?? text.value.length
  const end = el.selectionEnd ?? text.value.length
  text.value = text.value.slice(0, start) + code + text.value.slice(end)
  nextTick(() => {
    autoGrow()
    el.focus()
    const pos = start + code.length
    el.setSelectionRange(pos, pos)
  })
}

function onPaste(event: ClipboardEvent) {
  const files = imagesFromDataTransfer(event.clipboardData)
  if (!files.length) return
  event.preventDefault()
  focused.value = true
  addFiles(files)
}

function onDrop(event: DragEvent) {
  const files = imagesFromDataTransfer(event.dataTransfer)
  if (!files.length) return
  focused.value = true
  addFiles(files)
}

function autoGrow() {
  const el = input.value
  if (!el) return
  el.style.height = 'auto'
  el.style.height = Math.min(200, el.scrollHeight) + 'px'
}
onMounted(autoGrow)
watch(text, autoGrow, { flush: 'post' })

function onFocusIn() {
  focused.value = true
}

function onFocusOut(event: FocusEvent) {
  const next = event.relatedTarget
  if (next instanceof Node && composerEl.value?.contains(next)) return
  window.setTimeout(() => {
    const inside = document.activeElement instanceof Node && composerEl.value?.contains(document.activeElement)
    focused.value = Boolean(inside)
  }, 120)
}

function blurInput() {
  input.value?.blur()
}

let clearSubmitted: (() => void) | undefined
function reset() {
  clearSubmitted?.()
  clear()
  nextTick(autoGrow)
}

async function submit() {
  const body = text.value.trim()
  if ((!body && !images.value.length) || sending.value || uploading.value || challenge.value) return
  clearSubmitted = captureDraft()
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
      if (outcome.notice) toast(outcome.notice, { icon: 'info', duration: 4000 })
      emit('sent', outcome.postId)
    } else {
      toast(t('验证码不正确，请再试一次', 'Incorrect verification code. Try again.'), { icon: 'info' })
    }
  } catch (err) {
    cancel()
    toast(errorMessage(err), { icon: 'info', duration: 4000 })
  }
}
</script>

<template>
  <div v-if="!session.user" class="composer composer-guest" :class="{ 'is-floating': floating }">
    <Icon name="user" :size="18" />
    <span class="grow">{{ t('登录后参与回复', 'Log in to reply') }}</span>
    <button class="btn btn-primary btn-sm" type="button" @click="openModal('login')">{{ t('登录', 'Log in') }}</button>
  </div>

  <div
    v-else
    ref="composerEl"
    class="composer"
    :class="{ 'is-focus': engaged, 'is-floating': floating }"
    @focusin="onFocusIn"
    @focusout="onFocusOut"
    @dragover.prevent
    @drop.prevent="onDrop"
  >
    <div class="row">
      <Avatar :src="avatarUrl(session.user.portrait)" :name="session.user.name" :size="32" :radius="16" />
      <textarea
        ref="input"
        v-model="text"
        rows="1"
        class="composer-input selectable"
        :placeholder="
          engaged
            ? t(
                '写下你的回复… (Ctrl+Enter 发送，支持粘贴/拖拽图片)',
                'Reply… Paste or drop images. Ctrl+Enter to send.'
              )
            : t('写下你的回复…', 'Write a reply…')
        "
        @paste="onPaste"
        @keydown.ctrl.enter="confirmKey($event, submit)"
        @keydown.esc="!isImeKey($event) && blurInput()"
      ></textarea>
      <button
        class="btn btn-primary btn-sm send"
        type="button"
        :title="t('回复 (Ctrl+Enter)', 'Reply (Ctrl+Enter)')"
        :disabled="(!text.trim() && !images.length) || sending || uploading || !!challenge"
        @click="submit"
      >
        <span v-if="sending || uploading" class="btn-spinner" /><Icon v-else name="send" :size="14" />{{
          uploading ? t('上传中…', 'Uploading…') : sending ? t('发送中…', 'Sending…') : t('回复', 'Reply')
        }}
      </button>
    </div>
    <ImagePicker
      v-model:save-origin="saveOrigin"
      v-model:watermark="watermark"
      :images="images"
      :uploading="uploading"
      @picked="addFiles"
      @remove="remove"
    >
      <template #before>
        <EmoticonPicker @select="insertEmoticon" @open-change="emoOpen = $event" />
      </template>
      <span class="grow" />
      <span v-if="engaged" class="hint"
        >{{
          settings.incognito
            ? t('仅本次会话保留文字', 'Text saved for this session only')
            : t('文字草稿保存在本机', 'Text draft saved locally')
        }}
        · {{ t('Ctrl+Enter 发送', 'Ctrl+Enter to send') }}</span
      >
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
.composer.is-floating {
  margin-top: 0;
  background: color-mix(in srgb, var(--bg-surface) 92%, transparent);
  backdrop-filter: blur(18px) saturate(1.2);
  -webkit-backdrop-filter: blur(18px) saturate(1.2);
  box-shadow:
    0 0 0 1px var(--stroke-strong),
    var(--shadow-lg);
}
.composer.is-focus {
  background: var(--bg-surface);
  box-shadow:
    0 0 0 1px var(--accent-border),
    var(--shadow-sm);
}
.composer.is-floating.is-focus {
  box-shadow:
    0 0 0 1px var(--accent-border),
    var(--shadow-lg);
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
  min-width: 0;
  min-height: 32px;
  max-height: 200px;
  padding: 6px 0 0;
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
  flex-wrap: wrap;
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
