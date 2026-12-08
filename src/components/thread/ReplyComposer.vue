<script setup lang="ts">
/* 帖子页底部的回复框：回复主题（在末楼之后新增一层），可带图。 */
import { nextTick, ref } from 'vue'
import Icon from '../ui/Icon.vue'
import CaptchaChallenge from './CaptchaChallenge.vue'
import { call, errorMessage } from '../../lib/api'
import { commands, type UploadedImage } from '../../bindings'
import { avatarUrl } from '../../lib/format'
import { usePost, type Posted } from '../../composables/usePost'
import { session } from '../../stores/session'
import { openModal, toast } from '../../stores/ui'

/** 上传前在本地压一遍：最长边不超过这个像素数。 */
const MAX_EDGE = 1280
const MAX_IMAGES = 9

const props = defineProps({
  threadId: { type: Number, required: true },
  forumId: { type: Number, required: true },
  forumName: { type: String, required: true }
})
const emit = defineEmits<{ sent: [postId: number] }>()

const text = ref('')
const focus = ref(false)
const input = ref<HTMLTextAreaElement | null>(null)
const picker = ref<HTMLInputElement | null>(null)
/** 已上传成功的图片；发送时把它们的内容片段拼进正文。 */
const images = ref<UploadedImage[]>([])
const uploading = ref(false)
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

/** 本地压缩成 JPEG 字节（动图只保留第一帧）。 */
async function compress(file: File): Promise<{ bytes: number[]; width: number; height: number }> {
  const bitmap = await createImageBitmap(file)
  const scale = Math.min(1, MAX_EDGE / Math.max(bitmap.width, bitmap.height))
  const width = Math.max(1, Math.round(bitmap.width * scale))
  const height = Math.max(1, Math.round(bitmap.height * scale))
  const canvas = document.createElement('canvas')
  canvas.width = width
  canvas.height = height
  const context = canvas.getContext('2d')
  if (!context) throw new Error('无法处理这张图片')
  context.drawImage(bitmap, 0, 0, width, height)
  bitmap.close()
  const blob = await new Promise<Blob>((resolve, reject) =>
    canvas.toBlob((result) => (result ? resolve(result) : reject(new Error('图片压缩失败'))), 'image/jpeg', 0.9)
  )
  return { bytes: Array.from(new Uint8Array(await blob.arrayBuffer())), width, height }
}

async function upload(file: File) {
  uploading.value = true
  try {
    const image = await compress(file)
    const uploaded = await call(
      commands.uploadImage({ ...image, forumName: props.forumName, watermark: 'none', saveOrigin: false })
    )
    images.value = [...images.value, uploaded]
  } catch (err) {
    toast(errorMessage(err), { icon: 'info' })
  } finally {
    uploading.value = false
  }
}

function pick() {
  picker.value?.click()
}

function onPicked(event: Event) {
  const picker = event.target as HTMLInputElement
  const files = Array.from(picker.files ?? [])
  // 同一个文件连选两次也要能触发 change
  picker.value = ''
  const room = MAX_IMAGES - images.value.length
  if (files.length > room) toast(`最多带 ${MAX_IMAGES} 张图`, { icon: 'info' })
  for (const file of files.slice(0, Math.max(0, room))) void upload(file)
}

function removeImage(picId: string) {
  images.value = images.value.filter((image) => image.picId !== picId)
}

async function submit() {
  const body = text.value.trim()
  if ((!body && !images.value.length) || sending.value || uploading.value) return
  const content = [body, ...images.value.map((image) => image.contentTag)].join('\n')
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
  text.value = ''
  images.value = []
  nextTick(autoGrow)
  if (outcome.notice) toast(outcome.notice, { icon: 'info', duration: 4000 })
  emit('sent', outcome.postId)
}

/** 用户输完验证码：带答案把刚才那次提交重发。 */
async function onCaptcha(code: string) {
  try {
    const outcome = await answer(code)
    if (outcome) {
      text.value = ''
      images.value = []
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
    <div v-if="images.length" class="thumbs">
      <div v-for="image in images" :key="image.picId" class="thumb">
        <img :src="image.url" alt="" draggable="false" />
        <button class="icon-btn icon-btn-sm thumb-del" type="button" title="移除" @click="removeImage(image.picId)">
          <Icon name="closeSm" :size="12" />
        </button>
      </div>
    </div>
    <div v-if="focus" class="tools">
      <input ref="picker" type="file" accept="image/*" multiple hidden @change="onPicked" />
      <button
        class="icon-btn icon-btn-sm"
        type="button"
        title="插入图片"
        :disabled="images.length >= MAX_IMAGES || uploading"
        @click="pick"
      >
        <Icon name="imageAdd" :size="16" />
      </button>
      <span class="grow" />
      <span class="hint"><Icon name="shieldCheck" :size="14" />文明发言，共同维护良好讨论氛围</span>
    </div>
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
.thumbs {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  margin-top: 8px;
}
.thumb {
  position: relative;
  width: 64px;
  height: 64px;
  border-radius: var(--radius-sm);
  overflow: hidden;
}
.thumb img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}
.thumb-del {
  position: absolute;
  top: 2px;
  right: 2px;
  color: #fff;
  background: rgba(0, 0, 0, 0.55);
}
.tools {
  display: flex;
  align-items: center;
  gap: 2px;
  margin-top: 6px;
  padding-top: 6px;
  border-top: 1px solid var(--stroke);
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
