import { afterEach, beforeEach, expect, it } from 'vitest'
import { session } from '../src/stores/session.ts'
import { settings } from '../src/stores/settings.ts'
import { clearReplyDrafts, useReplyDraft } from '../src/stores/replyDrafts.ts'

const alice = { uid: 101, name: '甲', portrait: '' }

beforeEach(() => {
  localStorage.clear()
  session.user = alice
})
afterEach(() => {
  session.user = null
  settings.incognito = false
})

it('无痕草稿仅保留在内存，切换账号会清掉无痕草稿并隔离普通草稿', () => {
  const { text } = useReplyDraft(() => '1:2:3')
  text.value = '本机草稿'
  settings.incognito = true
  expect(text.value).toBe('')
  text.value = '临时文字'
  window.dispatchEvent(new Event('pagehide'))
  const raw = localStorage.getItem('unitieba.replyDrafts.v1.101')
  expect(raw).toContain('本机草稿')
  expect(raw).not.toContain('临时文字')
  session.user = { uid: 202, name: '乙', portrait: '' }
  expect(text.value).toBe('')
  settings.incognito = false
  expect(text.value).toBe('')
  session.user = alice
  expect(text.value).toBe('本机草稿')
  clearReplyDrafts()
  expect(localStorage.getItem('unitieba.replyDrafts.v1.101')).toBeNull()
  settings.incognito = true
  expect(text.value).toBe('')
})

it('先前提交的迟到结果不会清空新编辑的文字', () => {
  const { text, captureDraft } = useReplyDraft(() => '1')
  text.value = '已提交'
  const done = captureDraft()
  text.value = '新内容'
  done()
  expect(text.value).toBe('新内容')
})
