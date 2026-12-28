<script setup lang="ts">
import { t } from '../../../lib/i18n.ts'
/* 发新帖弹窗（实验室功能）：标题 + 正文 + 图片（原图/水印）+ 分区 + 求助贴/主页隐藏/内容声明。 */
import { computed, nextTick, onMounted, ref } from 'vue'
import Icon from '../../ui/Icon.vue'
import CaptchaChallenge from '../../thread/CaptchaChallenge.vue'
import ImagePicker from '../../thread/ImagePicker.vue'
import EmoticonPicker from '../../thread/EmoticonPicker.vue'
import { call, errorMessage } from '../../../lib/api'
import { commands, type ThreadTab } from '../../../bindings'
import { imagesFromDataTransfer, useImages } from '../../../composables/useImages'
import { usePost, type Posted } from '../../../composables/usePost'
import { markForumFresh, rememberThread } from '../../../stores/library'
import { closeModal, toast } from '../../../stores/ui'
import { openThread } from '../../../stores/workspace.ts'
import { confirmKey } from '../../../lib/keyboard.ts'

const props = defineProps<{
  forumId: number
  forumName: string
}>()

const TITLE_MAX = 31
const BODY_MAX = 20000

const title = ref('')
const body = ref('')
const tabs = ref<ThreadTab[]>([])
const selectedTab = ref<ThreadTab | null>(null)
const isQuestion = ref(false)
const hideInHomepage = ref(false)
const contentStatement = ref('')

const titleInput = ref<HTMLInputElement | null>(null)
const bodyInput = ref<HTMLTextAreaElement | null>(null)
const { images, uploading, saveOrigin, watermark, addFiles, remove, contentWithImages } = useImages(
  () => props.forumName
)
const { sending, challenge, send, answer, cancel } = usePost()

const canSend = computed(
  () => (!!title.value.trim() || !!body.value.trim() || images.value.length > 0) && !sending.value && !uploading.value
)

onMounted(async () => {
  void nextTick(() => titleInput.value?.focus())
  try {
    tabs.value = await call(commands.getForumTabs(props.forumName))
  } catch {
    tabs.value = []
  }
})

function insertEmoticon(code: string): void {
  const el = bodyInput.value
  if (!el) {
    body.value += code
    return
  }
  const start = el.selectionStart ?? body.value.length
  const end = el.selectionEnd ?? body.value.length
  body.value = body.value.slice(0, start) + code + body.value.slice(end)
  void nextTick(() => {
    el.focus()
    const pos = start + code.length
    el.setSelectionRange(pos, pos)
  })
}

function onPaste(event: ClipboardEvent): void {
  const files = imagesFromDataTransfer(event.clipboardData)
  if (!files.length) return
  event.preventDefault()
  addFiles(files)
}

function onDrop(event: DragEvent): void {
  const files = imagesFromDataTransfer(event.dataTransfer)
  if (!files.length) return
  addFiles(files)
}

function finish(outcome: Posted): void {
  closeModal()
  rememberThread(outcome.threadId, title.value.trim(), props.forumId)
  markForumFresh(props.forumId)
  if (outcome.notice) toast(outcome.notice, { icon: 'info', duration: 4000 })
  else toast(t('发布成功', 'Thread posted'), { icon: 'checkCircle' })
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
            isQuestion: isQuestion.value,
            hideInHomepage: hideInHomepage.value,
            contentStatement: contentStatement.value.trim(),
            tab: selectedTab.value
          },
          captcha
        )
      )
    )
  } catch (err) {
    toast(errorMessage(err), { icon: 'info', duration: 4000 })
    return
  }
  if (outcome) finish(outcome)
}

async function onCaptcha(code: string): Promise<void> {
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
  <div class="modal-body np" @dragover.prevent @drop.prevent="onDrop">
    <div class="np-forum">
      <Icon name="navForums" :size="16" />{{ t('发布到：', 'Post to ') }}<b>{{ forumName }}{{ t('吧', '') }}</b>
    </div>

    <div v-if="tabs.length" class="np-tabs" role="radiogroup" :aria-label="t('帖子分区', 'Thread category')">
      <button class="chip np-tab" :class="{ 'is-on': selectedTab === null }" type="button" @click="selectedTab = null">
        {{ t('不选分区', 'No category') }}
      </button>
      <button
        v-for="tab in tabs"
        :key="tab.tabId"
        class="chip np-tab"
        :class="{ 'is-on': selectedTab?.tabId === tab.tabId }"
        type="button"
        @click="selectedTab = tab"
      >
        {{ tab.tabName }}
      </button>
    </div>

    <input
      ref="titleInput"
      v-model="title"
      class="np-title selectable"
      :maxlength="TITLE_MAX"
      :placeholder="t('标题（最多 31 字）', 'Title (up to 31 characters)')"
    />
    <textarea
      ref="bodyInput"
      v-model="body"
      class="np-body selectable"
      rows="8"
      :maxlength="BODY_MAX"
      :placeholder="
        t(
          '分享你的想法…（Ctrl+Enter 发布，支持粘贴或拖拽图片）',
          'Share your thoughts… Paste or drop images here. Press Ctrl+Enter to post.'
        )
      "
      @paste="onPaste"
      @keydown.ctrl.enter="confirmKey($event, publish)"
    ></textarea>
    <div class="np-meta">
      <div class="np-opts">
        <label class="np-check"><input v-model="isQuestion" type="checkbox" />{{ t('求助贴', 'Question') }}</label>
        <label class="np-check"
          ><input v-model="hideInHomepage" type="checkbox" />{{ t('个人主页隐藏', 'Hide from profile') }}</label
        >
        <input
          v-model="contentStatement"
          class="np-stmt selectable"
          maxlength="40"
          :placeholder="t('可选：内容声明（如原创声明）', 'Content statement (optional)')"
        />
      </div>
      <span class="np-count">{{ body.length }} / {{ BODY_MAX }}</span>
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
        <EmoticonPicker @select="insertEmoticon" />
      </template>
    </ImagePicker>

    <div class="np-foot">
      <span class="np-hint">{{
        t('发布即表示同意吧规与社区规范', 'By posting, you agree to the forum rules and community guidelines.')
      }}</span>
      <button class="btn" type="button" :disabled="sending" @click="closeModal()">{{ t('取消', 'Cancel') }}</button>
      <button class="btn btn-primary" type="button" :disabled="!canSend" @click="publish">
        <span v-if="sending" class="np-spinner" /><Icon v-else name="send" :size="15" />{{
          sending ? t('发布中…', 'Posting…') : t('发布', 'Post')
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
.np-tabs {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-top: 8px;
}
.np-tab {
  height: 24px;
  padding: 0 9px;
  font-size: var(--fs-2xs);
  background: transparent;
  box-shadow: inset 0 0 0 1px var(--stroke-strong);
  color: var(--text-2);
}
.np-tab:hover {
  background: var(--bg-subtle);
  color: var(--text-1);
}
.np-tab.is-on {
  background: var(--accent-soft);
  color: var(--accent);
  box-shadow: inset 0 0 0 1px var(--accent-border);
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
  min-height: 170px;
}
.np-body:focus {
  outline: 0;
  box-shadow: 0 0 0 1px var(--accent-border);
}
.np-meta {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  margin-top: 6px;
  flex-wrap: wrap;
}
.np-opts {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 10px;
  flex: 1;
  min-width: 0;
}
.np-check {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  font-size: var(--fs-xs);
  color: var(--text-2);
  cursor: pointer;
}
.np-check input {
  accent-color: var(--accent);
}
.np-stmt {
  flex: 1;
  min-width: 140px;
  max-width: 240px;
  height: 26px;
  padding: 0 8px;
  border: 0;
  border-radius: var(--radius-xs);
  background: var(--bg-sunken);
  box-shadow: inset 0 0 0 1px var(--stroke);
  font-size: var(--fs-2xs);
  color: var(--text-1);
}
.np-stmt:focus {
  outline: 0;
  box-shadow: inset 0 0 0 1px var(--accent-border);
}
.np-count {
  font-size: var(--fs-2xs);
  color: var(--text-3);
  white-space: nowrap;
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
.np-spinner {
  width: 14px;
  height: 14px;
  border-radius: 50%;
  border: 2px solid currentColor;
  border-right-color: transparent;
  animation: spin 0.7s linear infinite;
}
</style>
