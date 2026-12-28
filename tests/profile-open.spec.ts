import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { clearMocks } from '@tauri-apps/api/mocks'
import { commands, type UserContentItem } from '../src/bindings.ts'
import { installMockBackend } from '../src/dev/mock-backend.ts'
import { cardFromUserThread } from '../src/lib/models.ts'
import { forumOf } from '../src/stores/library.ts'
import { session } from '../src/stores/session.ts'
import { resetSettings, settings } from '../src/stores/settings.ts'
import { activeRoute, activeTab, back, navigate, openSide, ws, type Pane, type Route } from '../src/stores/workspace.ts'
import ThreadCard from '../src/components/post/ThreadCard.vue'
import ProfileView from '../src/views/ProfileView.vue'

const initialWorkspace = JSON.stringify(ws)
const item: UserContentItem = {
  threadId: 601,
  postId: 602,
  forumId: 73,
  forumName: '旅行',
  title: '游记',
  text: '旅途见闻',
  images: [],
  originImages: [],
  replyNum: 1,
  viewNum: 2,
  shareNum: 0,
  agree: 0,
  createTime: 1,
  author: null,
  isThread: true,
  isSubPost: false
}

enableAutoUnmount(afterEach)
beforeEach(() => {
  Object.assign(ws, JSON.parse(initialWorkspace))
  resetSettings()
  installMockBackend()
  session.ready = true
  session.user = { uid: 12, name: '旅行者', portrait: '' }
  vi.spyOn(commands, 'getUserThreads').mockResolvedValue({ status: 'ok', data: { author: null, items: [item] } })
  vi.spyOn(commands, 'getUserPosts').mockResolvedValue({
    status: 'ok',
    data: {
      author: null,
      items: [
        { ...item, isThread: false },
        { ...item, isThread: false, isSubPost: true, postId: 603 }
      ]
    }
  })
  vi.spyOn(commands, 'getFollowForums').mockResolvedValue({
    status: 'ok',
    data: { hasMore: false, forums: [{ fid: 73, fname: '旅行', level: 5, exp: 10 }] }
  })
})
afterEach(() => {
  session.user = null
  session.ready = false
  clearMocks()
  vi.restoreAllMocks()
})

async function profile(tab: string, pane: Pane = 'left') {
  const route: Route = { view: 'profile', tab }
  if (pane === 'right') openSide(route)
  else navigate(route)
  const view = mount(ProfileView, { props: { route, pane, tabId: activeTab(pane)!.id } })
  await flushPromises()
  return view
}

const thread = { view: 'thread', threadId: 601 }
const forum = { view: 'bar', forumId: 73, forumName: '旅行' }
const entries = [
  { tab: 'threads', selector: '.pc-title', target: thread },
  { tab: 'threads', selector: '.pc-forum', target: forum },
  { tab: 'posts', selector: '.rg-origin', target: thread },
  { tab: 'posts', selector: '[data-pid="602"]', target: { ...thread, postId: 602 } },
  { tab: 'posts', selector: '[data-pid="603"]', target: { ...thread, commentId: 603 } },
  { tab: 'forums', selector: '.row', target: forum }
]

describe.each(entries)('个人主页 $tab 中的 $selector', ({ tab, selector, target }) => {
  it.each(['current', 'tab', 'split'] as const)('普通点击遵守 %s 设置并保留来源', async (mode) => {
    settings.threadOpenMode = mode
    const host = await profile(tab)
    await host.get(selector).trigger('click')
    expect(activeRoute(mode === 'split' ? 'right' : 'left')).toMatchObject(target)
    expect(ws.tabs).toHaveLength(mode === 'current' ? 1 : 2)
    expect(ws.split).toBe(mode === 'split')
    if (target.view === 'bar') expect(forumOf(73)?.name).toBe('旅行')
    if (mode !== 'split') expect(back()).toBe(true)
    expect(activeRoute('left')).toMatchObject({ view: 'profile', tab })
  })

  it('右侧个人主页从来源窗格打开，不依赖全局焦点', async () => {
    settings.threadOpenMode = 'split'
    const host = await profile(tab, 'right')
    expect(ws.focused).toBe('left')
    await host.get(selector).trigger('click')
    expect(activeRoute('left')).toMatchObject(target)
    expect(activeRoute('right')).toMatchObject({ view: 'profile', tab })
  })

  it.each(['ctrlKey', 'metaKey'])('%s 临时覆盖分屏偏好', async (key) => {
    settings.threadOpenMode = 'split'
    const host = await profile(tab)
    await host.get(selector).trigger('click', { [key]: true })
    expect(ws.split).toBe(false)
    expect(ws.tabs).toHaveLength(2)
    expect(activeRoute('left')).toMatchObject(target)
    expect(settings.threadOpenMode).toBe('split')
  })

  it.each([
    { event: 'auxclick', options: { button: 1 } },
    { event: 'click', options: { shiftKey: true } }
  ])('中键或 Shift ($event) 只打开指定内容到对侧', async ({ event, options }) => {
    settings.threadOpenMode = 'current'
    const host = await profile(tab)
    await host.get(selector).trigger(event, options)
    expect(ws.tabs).toHaveLength(2)
    expect(activeRoute('right')).toMatchObject(target)
    expect(activeRoute('left')?.view).toBe('profile')
    expect(settings.threadOpenMode).toBe('current')
  })
})

it('键盘打开关注的吧也遵守新标签偏好', async () => {
  settings.threadOpenMode = 'tab'
  const host = await profile('forums')
  await host.get('.row').trigger('keydown', { key: 'Enter' })
  expect(ws.tabs).toHaveLength(2)
  expect(activeRoute('left')).toMatchObject(forum)
})

it('普通信息流卡片仍在原标签进吧', async () => {
  settings.threadOpenMode = 'split'
  const card = cardFromUserThread(item, { id: 73, name: '旅行', avatar: '' })
  const view = mount(ThreadCard, { props: { card } })
  await view.get('.pc-forum').trigger('click')
  expect(ws.split).toBe(false)
  expect(ws.tabs).toHaveLength(1)
  expect(activeRoute('left')).toMatchObject({ view: 'bar', forumId: 73 })
})
