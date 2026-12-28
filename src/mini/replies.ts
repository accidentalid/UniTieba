import { ref, watch } from 'vue'
import { commands } from '../bindings.ts'
import { usePost } from '../composables/usePost.ts'
import { call, errorMessage } from '../lib/api.ts'
import { t } from '../lib/i18n.ts'
import { forumOf, threadForumOf } from '../stores/library.ts'
import { useReplyDraft } from '../stores/replyDrafts.ts'
import { session } from '../stores/session.ts'
import { settings } from '../stores/settings.ts'
import { closeModal, openModal, ui } from '../stores/ui.ts'
import type { ComposerState, ReplyRequest } from './model.ts'

// 只在主窗口创建。子窗没有账号凭据、草稿持久化或验证码处理逻辑。
export function installMiniReplies(
  epoch: () => number,
  publish: (state: ComposerState) => Promise<void>,
  focusMain: () => Promise<void>
) {
  const tid = ref(0)
  const { text, captureDraft } = useReplyDraft(() => String(tid.value))
  let lastText = ''
  let pending: { tid: number; post: ReturnType<typeof usePost>; clear: () => void } | undefined

  function sync(notice = '', postId?: number) {
    if (!tid.value || !settings.labPosting || !session.user) return
    lastText = text.value
    return publish({
      type: 'composer',
      epoch: epoch(),
      tid: tid.value,
      draft: lastText,
      sending: pending?.tid === tid.value,
      notice,
      postId
    })
  }

  const stopDraft = watch(text, (value) => {
    // 不把每次按键回送给正在输入的子窗，避免旧消息覆盖新输入。
    if (lastText !== value) void sync()
  })
  function finish(notice: string, postId?: number) {
    const target = pending?.tid
    pending = undefined
    if (ui.modal?.type === 'miniCaptcha') closeModal()
    if (target === tid.value) void sync(notice, postId)
  }
  const stopModal = watch(
    () => ui.modal?.type,
    (type, previous) => {
      if (previous === 'miniCaptcha' && type !== previous && pending && !pending.post.sending.value)
        finish(t('已取消验证，草稿已保留', 'Verification canceled. Draft kept.'))
    },
    { flush: 'sync' }
  )

  async function submit(code?: string) {
    const task = pending
    if (!task || task.post.sending.value || !settings.labPosting || !session.user) return
    const post = task.post
    try {
      const forum = forumOf(threadForumOf(task.tid) ?? 0)
      if (!forum?.id || !forum.name) {
        finish(t('请先刷新帖子后再回复', 'Refresh the thread before replying.'))
        return
      }
      const content = text.value.trim()
      const posted =
        code === undefined
          ? await post.send((captcha) =>
              call(
                commands.addPost(
                  {
                    forumId: forum.id,
                    forumName: forum.name,
                    threadId: task.tid,
                    target: 'thread',
                    content
                  },
                  captcha
                )
              )
            )
          : await post.answer(code)
      if (posted) task.clear()
      if (pending !== task) return
      if (posted) {
        finish(posted.notice || t('回复成功', 'Reply sent'), posted.postId)
        return
      }
      if (ui.modal && ui.modal.type !== 'miniCaptcha') {
        finish(t('请关闭主窗口中的弹窗后重试', 'Close the dialog in the main window and try again.'))
        return
      }
      openModal('miniCaptcha', {
        class: 'modal-body',
        challenge: post.challenge.value,
        onSubmit: (answer: string) => {
          if (pending === task) void submit(answer)
        },
        onCancel: closeModal
      })
      if (task.tid === tid.value) void sync(t('请在主窗口完成验证', 'Verify in the main window.'))
      await focusMain()
    } catch (err) {
      if (pending === task) finish(errorMessage(err))
    }
  }

  function receive(msg: ReplyRequest) {
    if (!session.user || !settings.labPosting || !Number.isSafeInteger(msg.tid) || msg.tid < 0) return
    if (msg.type === 'select-thread') {
      tid.value = msg.tid
      return sync()
    }
    if (!msg.tid || msg.tid !== tid.value || typeof msg.content !== 'string') return
    if (msg.type === 'draft') {
      if (pending?.tid !== msg.tid) text.value = lastText = msg.content
      return
    }
    if (msg.type !== 'reply' || !msg.content.trim()) return
    if (pending) return sync(t('请等待上一条回复完成', 'Wait for the previous reply to finish.'))
    if (msg.content !== text.value)
      return sync(t('草稿已更新，请确认后发送', 'Draft updated. Review it before sending.'))
    pending = { tid: msg.tid, post: usePost(), clear: captureDraft() }
    void sync()
    return submit()
  }
  function reset() {
    tid.value = 0
    lastText = ''
    pending = undefined
    if (ui.modal?.type === 'miniCaptcha') closeModal()
  }
  const stopSetting = watch(() => settings.labPosting, reset, { flush: 'sync' })
  return {
    receive,
    reset,
    stop() {
      reset()
      stopDraft()
      stopModal()
      stopSetting()
    }
  }
}
