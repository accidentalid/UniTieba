import { beforeEach, describe, expect, it } from 'vitest'
import { resetSettings, settings } from '../src/stores/settings.ts'
import { ui } from '../src/stores/ui.ts'
import {
  MAX_THREAD_TABS,
  activateTab,
  activeRoute,
  activeTab,
  back,
  closeTab,
  createTab,
  duplicateTab,
  forward,
  isReader,
  navigate,
  newTab,
  openSide,
  openThread,
  routeKey,
  ws,
  type Route
} from '../src/stores/workspace.ts'

// ws 是模块级单例，先快照初始状态，每个用例前恢复，避免用例间泄漏
const INITIAL_WS = JSON.parse(JSON.stringify(ws))

beforeEach(() => {
  resetSettings()
  ui.toasts = []
  Object.assign(ws, JSON.parse(JSON.stringify(INITIAL_WS)))
})

describe('帖子标签上限', () => {
  it('左右窗格共用 20 个帖子名额，保留对侧复用、普通标签和关闭后重新打开', () => {
    expect(MAX_THREAD_TABS).toBe(20)
    openThread(1, { shift: true })
    for (let id = 2; id <= MAX_THREAD_TABS; id++) expect(openThread(id)).toBe('new')
    const reader = activeTab('left')!
    duplicateTab(reader.id)
    expect(openThread(21, { ctrl: true })).toBe('blocked')
    expect(openSide({ view: 'thread', threadId: 21 }, { newTab: true })).toBe(false)
    expect(ui.toasts).toHaveLength(1)
    expect(ui.toasts[0]?.text).toContain('20')
    expect(activeTab('left')).toBe(reader)
    expect(openThread(22, { middle: true })).toBe('side')
    expect(activeRoute('right')?.threadId).toBe(22)
    expect(newTab()).toBeTruthy()
    expect(ws.tabs.filter(isReader)).toHaveLength(MAX_THREAD_TABS)
    closeTab(reader.id)
    expect(openThread(23)).toBe('new')
    expect(ws.tabs.filter(isReader)).toHaveLength(MAX_THREAD_TABS)
  })

  it('满额时直接导航、当前页和历史记录都不能多开，拒绝分屏时不留下空窗格', () => {
    settings.threadOpenMode = 'current'
    openThread(1)
    navigate({ view: 'settings' })
    for (let id = 2; id <= MAX_THREAD_TABS + 1; id++) openThread(id, { ctrl: true })
    const last = activeTab('left')!
    expect(openThread(22)).toBe('inplace')
    activateTab('home')
    expect(openThread(23)).toBe('blocked')
    expect(createTab('right', { view: 'thread', threadId: 24 })).toBeNull()
    expect(openThread(25, { shift: true })).toBe('blocked')
    expect(ws.split).toBe(false)
    expect(back()).toBe(false)
    expect(activeRoute('left')?.view).toBe('settings')
    closeTab(last.id)
    expect(back()).toBe(true)
    expect(back()).toBe(true)
    openThread(26, { ctrl: true })
    activateTab('home')
    expect(forward()).toBe(false)
    expect(activeRoute('left')?.view).toBe('home')
    expect(ws.tabs.filter(isReader)).toHaveLength(MAX_THREAD_TABS)
  })
})

describe('workspace store', () => {
  it('routeKey：相同路由得到相同 key，不同路由得到不同 key', () => {
    expect(routeKey(null)).toBe('')

    // 路由里的 id 是数字（tid / fid）
    const a: Route = { view: 'thread', threadId: 101 }
    // 相同路由（不同对象、相同字段）→ 相同 key
    expect(routeKey(a)).toBe(routeKey({ view: 'thread', threadId: 101 }))
    // 不同 threadId → 不同 key
    expect(routeKey(a)).not.toBe(routeKey({ view: 'thread', threadId: 202 }))
    // 额外字段必须参与 key（防止路由字段清单被写死/截断）
    expect(routeKey(a)).not.toBe(routeKey({ view: 'thread', threadId: 101, cat: 'op' }))
    // 吧页按 id 和按吧名是两条不同的路由
    expect(routeKey({ view: 'bar', forumId: 5 })).not.toBe(routeKey({ view: 'bar', forumName: 'x' }))
    expect(routeKey({ view: 'home' })).not.toBe(routeKey({ view: 'home', scope: 'following' }))
    // 用户主页：「我的」、本人、别的用户是三条不同的路由
    expect(routeKey({ view: 'profile' })).not.toBe(routeKey({ view: 'profile', userId: 5 }))
    expect(routeKey({ view: 'profile', userId: 5 })).not.toBe(routeKey({ view: 'profile', userId: 6 }))
    // 不同位置的同名值 → 不同 key（防止字段顺序被交换）
    expect(routeKey({ view: 'home', q: 'x' })).not.toBe(routeKey({ view: 'home', tab: 'x' }))
  })

  it('boots with a single home tab in the left pane', () => {
    expect(ws.tabs).toHaveLength(1)
    expect(ws.tabs[0]?.id).toBe('home')
    expect(ws.tabs[0]?.pane).toBe('left')
    expect(ws.tabs[0]?.history[0]?.view).toBe('home')
    expect(ws.split).toBe(false)
    expect(ws.focused).toBe('left')
  })
})

describe('帖子打开方式', () => {
  it('选择当前页后在原标签页打开，保留后退入口和指定页码', () => {
    settings.threadOpenMode = 'current'
    expect(openThread(41, { page: 3 })).toBe('inplace')
    expect(activeTab('left')?.history).toHaveLength(2)
    expect(activeRoute('left')).toMatchObject({ threadId: 41, page: 3 })
    expect(ws.tabs).toHaveLength(1)
    expect(ws.split).toBe(false)
  })

  it('默认打开新标签页，后退时依次回到来源帖子和列表', () => {
    expect(openThread(41)).toBe('new')
    expect(activeTab('left')?.openerId).toBe('home')
    openThread(42)
    expect(activeRoute('left')?.threadId).toBe(42)
    expect(ws.tabs).toHaveLength(3)
    expect(ws.split).toBe(false)
    expect(back()).toBe(true)
    expect(activeRoute('left')?.threadId).toBe(41)
    expect(back()).toBe(true)
    expect(activeTab('left')?.id).toBe('home')
    expect(ws.tabs).toHaveLength(1)
  })

  it('分屏保留原列表与焦点，连续选择不同帖子复用对侧阅读页', () => {
    settings.threadOpenMode = 'split'
    expect(openThread(41)).toBe('side')
    const reader = activeTab('right')
    expect(ws.split).toBe(true)
    openThread(42, { postId: 421 })
    expect(ws.focused).toBe('left')
    expect(activeRoute('left')?.view).toBe('home')
    expect(activeTab('right')).toBe(reader)
    expect(activeRoute('right')).toMatchObject({ threadId: 42, postId: 421 })
    expect(ws.tabs).toHaveLength(2)
  })

  it('对侧非阅读页会保留，再点同一条通知可重新定位且不重复入栈', () => {
    openSide({ view: 'settings' })
    const other = activeTab('right')
    settings.threadOpenMode = 'split'
    openThread(41, { commentId: 901 })
    const target = activeRoute('right')
    openThread(41, { commentId: 901 })
    expect(activeRoute('right')).toEqual(target)
    expect(activeRoute('right')).not.toBe(target)
    expect(activeTab('right')?.history).toHaveLength(1)
    expect(other?.history[0]?.view).toBe('settings')
    expect(ws.tabs).toHaveLength(3)
  })

  it('Ctrl、Shift 和中键都可以临时覆盖偏好', () => {
    settings.threadOpenMode = 'split'
    expect(openThread(41, { ctrl: true })).toBe('new')
    expect(ws.split).toBe(false)
    settings.threadOpenMode = 'tab'
    expect(openThread(42, { shift: true })).toBe('side')
    expect(openThread(43, { middle: true })).toBe('side')
    expect(activeRoute('right')?.threadId).toBe(43)
    expect(settings.threadOpenMode).toBe('tab')
  })
})
