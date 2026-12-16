import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import { clearMocks } from '@tauri-apps/api/mocks'
import { installMockBackend } from '../src/dev/mock-backend.ts'
import { session } from '../src/stores/session.ts'
import { resetSettings, settings } from '../src/stores/settings.ts'
import {
  clearHistory,
  history,
  migrateLegacyHistory,
  pushSearchHistory,
  recentForums,
  recordHistory,
  recordingOwner,
  saveReadingProgress,
  searchHistory,
  touchForum
} from '../src/stores/library.ts'

const forum = { id: 1, name: '测试', avatar: '' }
const alice = { uid: 101, name: '甲', portrait: '' }
const bob = { uid: 202, name: '乙', portrait: '' }

function browse() {
  touchForum(forum)
  recordHistory(42, '测试帖', forum)
  pushSearchHistory('关键词')
}

function expectEmpty() {
  expect(recentForums.value).toEqual([])
  expect(history.value).toEqual([])
  expect(searchHistory.value).toEqual([])
}

beforeEach(() => {
  installMockBackend()
  session.ready = false
  session.user = null
  localStorage.clear()
  resetSettings()
})
afterEach(() => {
  clearMocks()
})

describe('本地记录', () => {
  it('续读按真实回复编号恢复，重复访问不丢失，清除、无痕和切号后不补记', () => {
    session.ready = true
    browse()
    const guest = recordingOwner.value
    saveReadingProgress(42, 1234, 78, guest)
    browse()
    session.ready = false
    session.ready = true
    expect(history.value[0]).toMatchObject({ tid: 42, postId: 1234, floor: 78 })
    settings.incognito = true
    saveReadingProgress(42, 2222, 79, guest)
    expect(history.value[0]?.postId).toBe(1234)
    settings.incognito = false
    session.user = alice
    browse()
    saveReadingProgress(42, 2222, 79, guest)
    expect(history.value[0]?.postId).toBeUndefined()
    session.user = null
    clearHistory()
    saveReadingProgress(42, 2222, 79, guest)
    expect(history.value).toEqual([])
  })
  it('进入无痕后不改写已有列表，也不调整旧条目的顺序', () => {
    session.ready = true
    browse()
    touchForum({ ...forum, id: 2 })
    recordHistory(43, '另一篇', forum)
    pushSearchHistory('另一个词')
    settings.incognito = true
    browse()
    session.ready = false
    session.ready = true
    expect(recentForums.value.map((item) => item.id)).toEqual([2, 1])
    expect(history.value.map((item) => item.tid)).toEqual([43, 42])
    expect(searchHistory.value).toEqual(['另一个词', '关键词'])
  })

  it('账号尚未确认和无痕时不记录，关闭无痕后不补写迟到的结果', () => {
    browse()
    session.ready = true
    settings.incognito = true
    const visit = recordingOwner.value
    browse()
    expectEmpty()
    settings.incognito = false
    touchForum(forum, visit)
    recordHistory(42, '测试帖', forum, visit)
    expectEmpty()
    for (const name of ['recentForums', 'history', 'searchHistory']) {
      expect(localStorage.getItem(`unitieba.${name}.v2.guest`)).toBeNull()
    }
  })

  it('游客和两个账号各自存取，切换期间的旧请求不会串号', () => {
    session.ready = true
    pushSearchHistory('游客')
    session.user = alice
    expectEmpty()
    browse()
    const visit = recordingOwner.value
    session.user = bob
    touchForum(forum, visit)
    recordHistory(42, '测试帖', forum, visit)
    expectEmpty()
    clearHistory()
    session.user = alice
    expect(recentForums.value).toEqual([forum])
    expect(history.value).toMatchObject([{ tid: 42 }])
    expect(searchHistory.value).toEqual(['关键词'])
    session.user = null
    expect(searchHistory.value).toEqual(['游客'])
    expect(history.value).toEqual([])
  })

  it('未分账号的旧记录仅在显式迁入后合并，保留当前搜索顺序并去重', () => {
    const key = 'unitieba.searchHistory.v1'
    localStorage.setItem(key, JSON.stringify(['旧词', '关键词']))
    session.user = alice
    session.ready = true
    expectEmpty()
    browse()
    settings.incognito = true
    expect(migrateLegacyHistory()).toBe(false)
    expect(localStorage.getItem(key)).not.toBeNull()
    settings.incognito = false
    expect(migrateLegacyHistory()).toBe(true)
    expect(localStorage.getItem(key)).toBeNull()
    expect(searchHistory.value).toEqual(['关键词', '旧词'])
    session.user = bob
    expectEmpty()
  })
})
