/* 回帖草稿只保存文字。多个标签页打开同一回复目标时共享同一份草稿。 */
import { t } from '../lib/i18n.ts'
import { computed, ref, watch } from 'vue'
import { session } from './session.ts'
import { settings } from './settings.ts'
import { toast } from './ui.ts'

export const REPLY_DRAFT_LIMIT = 30
const saved = ref(new Map<string, string>())
const temporary = ref(new Map<string, string>())
const active = computed(() => (settings.incognito ? temporary.value : saved.value))
export const replyDraftCount = computed(() => active.value.size)
const storageKey = computed(() => (session.user ? `unitieba.replyDrafts.v1.${session.user.uid}` : null))
let timer = 0
let dirty = false

function read(key: string | null): Map<string, string> {
  const result = new Map<string, string>()
  if (!key) return result
  try {
    const rows: unknown = JSON.parse(localStorage.getItem(key) ?? '[]')
    if (Array.isArray(rows)) {
      for (const row of rows.slice(-REPLY_DRAFT_LIMIT)) {
        if (Array.isArray(row) && typeof row[0] === 'string' && typeof row[1] === 'string') result.set(row[0], row[1])
      }
    }
  } catch {
    // 存储不可读时仍然允许输入。
  }
  return result
}

function flush(key = storageKey.value): void {
  clearTimeout(timer)
  if (!key || !dirty) return
  dirty = false
  try {
    if (saved.value.size) localStorage.setItem(key, JSON.stringify([...saved.value]))
    else localStorage.removeItem(key)
  } catch {
    toast(t('回复草稿未能同步到本机存储', 'Could not save the reply draft locally'), { icon: 'info' })
  }
}

watch(
  storageKey,
  (key, previous) => {
    if (previous) flush(previous)
    saved.value = read(key)
    temporary.value = new Map()
  },
  { immediate: true, flush: 'sync' }
)
window.addEventListener('pagehide', () => flush())

function update(list: Map<string, string>, key: string, value: string): void {
  list.delete(key)
  if (value) list.set(key, value)
  const first = list.keys().next().value
  if (list.size > REPLY_DRAFT_LIMIT && first !== undefined) list.delete(first)
  if (list !== saved.value || !storageKey.value) return
  dirty = true
  clearTimeout(timer)
  if (!value) flush()
  else timer = window.setTimeout(() => flush(), 250)
}

export function clearReplyDrafts(): void {
  active.value.clear()
  if (!settings.incognito) {
    dirty = true
    flush()
  }
}

export function useReplyDraft(target: () => string) {
  const text = computed({
    get: () => active.value.get(target()) ?? '',
    set: (value: string) => {
      if (session.user) update(active.value, target(), value)
    }
  })

  // 网络请求或验证可能晚于切换回复对象、关闭面板或继续编辑。只清除实际发出的那一版。
  function captureDraft() {
    const list = active.value
    const key = target()
    const submitted = list.get(key)
    return () => {
      if (submitted && list.get(key) === submitted) update(list, key, '')
    }
  }

  return { text, captureDraft }
}
