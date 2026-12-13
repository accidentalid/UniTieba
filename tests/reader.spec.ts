import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import { h, KeepAlive, nextTick, ref } from 'vue'
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { clearMocks } from '@tauri-apps/api/mocks'
import { commands, mockCommands, type CommentPage } from '../src/bindings.ts'
import { installMockBackend } from '../src/dev/mock-backend.ts'
import { call } from '../src/lib/api.ts'
import { closeModal, ui } from '../src/stores/ui.ts'
import { session } from '../src/stores/session.ts'
import { activeRoute, type Route } from '../src/stores/workspace.ts'
import { resetSettings, settings } from '../src/stores/settings.ts'
import NotificationsPopover from '../src/components/overlays/NotificationsPopover.vue'
import SubReplyModal from '../src/components/overlays/modals/SubReplyModal.vue'
import ThreadView from '../src/views/ThreadView.vue'
import SearchView from '../src/views/SearchView.vue'

enableAutoUnmount(afterEach)
beforeEach(() => {
  resetSettings()
  installMockBackend()
})
afterEach(() => {
  session.user = null
  closeModal()
  clearMocks()
})

it('回复、@我和赞各自区分楼层和楼中楼，遵循分屏设置', async () => {
  const user = { id: 2, name: '吧友', nickName: '', portrait: '' }
  const thread = { threadId: 1, title: '主题', forumId: 1, forumName: '测试' }
  const common = { user, text: '内容', createTime: 1, quotePost: null, quoteThread: null }
  const page = { currentPage: 1, hasMore: false, hasPrev: false }
  mockCommands({
    getReplys: () => ({
      ...page,
      items: [true, false].map((isFloor) => ({
        ...common,
        ...thread,
        isFloor,
        postId: isFloor ? 9001 : 102
      }))
    }),
    getAts: () => ({
      ...page,
      items: [3, 2, 1].map((kind) => ({
        ...common,
        thread,
        kind,
        postId: kind === 3 ? 9001 : kind === 2 ? 102 : 101
      }))
    }),
    getAgrees: () => ({
      ...page,
      items: [2, 1, 3].map((kind) => ({
        id: kind,
        user,
        thread,
        kind,
        createTime: 1,
        isDel: false,
        targetScheme: '',
        post: { user: null, text: '内容', postId: kind === 2 ? 9001 : kind === 1 ? 102 : 101 }
      }))
    })
  })
  settings.threadOpenMode = 'split'
  const popover = mount(NotificationsPopover)
  const tabs = popover.findAll('.seg-btn')
  expect(tabs).toHaveLength(3)
  for (const tab of tabs) {
    await tab.trigger('click')
    await flushPromises()
    const [comment, floor, topic] = popover.findAll('.notif')
    await comment!.trigger('click')
    expect(activeRoute('right')).toMatchObject({ threadId: 1, commentId: 9001, postId: undefined })
    await floor!.trigger('click')
    expect(activeRoute('right')).toMatchObject({ threadId: 1, postId: 102, commentId: undefined })
    if (topic) {
      await topic.trigger('click')
      expect(activeRoute('right')).toMatchObject({ threadId: 1, postId: undefined, commentId: undefined })
    }
  }
})

function reader(route: Route) {
  const active = ref(false)
  const host = mount({
    render: () =>
      h('div', { class: 'pane-scroll' }, [
        h(KeepAlive, null, { default: () => (active.value ? h(ThreadView, { route }) : null) })
      ])
  })
  return { host, active }
}

it('阅读页只在激活时监听滚动，恢复页面后不重复注册', async () => {
  const { host, active } = reader({ view: 'thread', threadId: 1 })
  const add = vi.spyOn(host.element, 'addEventListener')
  const remove = vi.spyOn(host.element, 'removeEventListener')
  active.value = true
  await flushPromises()
  expect(host.find('#floor-102').exists()).toBe(true)
  const listeners = () => add.mock.calls.filter(([event]) => event === 'scroll')
  expect(listeners()).toHaveLength(1)
  active.value = false
  await nextTick()
  const handler = listeners()[0]![1]
  expect(remove).toHaveBeenCalledWith('scroll', handler)
  active.value = true
  await nextTick()
  expect(listeners()).toHaveLength(2)
  expect(listeners()[1]![1]).toBe(handler)
})

async function commentContext(): Promise<CommentPage> {
  const { forum, thread, posts } = await call(commands.getPosts(1, 1, 30, 'asc', false, true, null))
  const floor = posts[1]!
  return {
    forum,
    thread: { ...thread, floorNum: posts.length },
    floor,
    page: { pageSize: 20, currentPage: 2, totalPage: 3, totalCount: 43, hasMore: true, hasPrev: true },
    comments: [{ ...floor, id: 9001, replyToUserId: 0 }]
  }
}

it('定位楼中楼先解析父楼层，切走后等待原阅读页重新激活才展示目标', async () => {
  const context = await commentContext()
  const getComments = vi.spyOn(commands, 'getComments').mockResolvedValue({ status: 'ok', data: context })
  const getPosts = vi.spyOn(commands, 'getPosts')
  settings.defaultOpOnly = true
  const { host, active } = reader({ view: 'thread', threadId: 1, commentId: 9001 })
  active.value = true
  await nextTick()
  active.value = false
  await flushPromises()
  expect(getComments).toHaveBeenCalledWith(1, 9001, 1, true, 'asc')
  expect(getPosts.mock.calls.map((args) => [args[4], args[6]])).toEqual([
    [false, 102],
    [false, null]
  ])
  expect(ui.modal).toBeNull()
  active.value = true
  await nextTick()
  expect(host.find('#floor-102.is-target').exists()).toBe(true)
  expect(ui.modal).toMatchObject({ type: 'subReply', postId: 102, highlightId: 9001, context })
  const modal = mount(SubReplyModal, { props: { threadId: 1, postId: 102, highlightId: 9001, context } })
  await flushPromises()
  expect(modal.find('.sr.is-target[data-id="9001"]').exists()).toBe(true)
  expect(getComments).toHaveBeenCalledTimes(1)
  await modal.get('.sr-note button').trigger('click')
  expect(getComments).toHaveBeenLastCalledWith(1, 102, 1, false, 'asc')
})

it('楼中楼按回复对象恢复草稿，输入法选词、失败及成功提交分别处理', async () => {
  const context = await commentContext()
  session.user = { uid: 10, name: '测试', portrait: '' }
  settings.labPosting = true
  vi.spyOn(commands, 'getComments').mockResolvedValue({ status: 'ok', data: context })
  const send = vi
    .spyOn(commands, 'addPost')
    .mockResolvedValueOnce({ status: 'error', error: { kind: 'network', code: null, message: '超时' } })
    .mockResolvedValue({ status: 'ok', data: { kind: 'posted', threadId: 1, postId: 103, notice: '', freshTbs: null } })
  const open = () => mount(SubReplyModal, { props: { threadId: 1, postId: 102 } })
  const editor = '.sr-composer .input > input'
  const modal = open()
  await flushPromises()
  const input = modal.get<HTMLInputElement>(editor)
  await input.setValue('给楼层的回复')
  await modal.get('.sr-reply').trigger('click')
  expect(input.element.value).toBe('')
  await input.setValue('给吧友的回复')
  await input.trigger('keydown', { key: 'Enter', ctrlKey: true, isComposing: true })
  await input.trigger('keydown', { key: 'Enter' })
  expect(send).not.toHaveBeenCalled()
  await input.trigger('keydown', { key: 'Enter', ctrlKey: true })
  await flushPromises()
  expect(send).toHaveBeenCalledTimes(1)
  expect(send.mock.calls[0]?.[0].target).toMatchObject({ subPost: { postId: 102, subPostId: 9001 } })
  modal.unmount()
  const restored = open()
  await flushPromises()
  const box = restored.get<HTMLInputElement>(editor)
  expect(box.element.value).toBe('给楼层的回复')
  await restored.get('.sr-reply').trigger('click')
  expect(box.element.value).toBe('给吧友的回复')
  await box.trigger('keydown', { key: 'Enter', ctrlKey: true })
  await flushPromises()
  expect(send).toHaveBeenCalledTimes(2)
  expect(box.element.value).toBe('给楼层的回复')
  await restored.get('.sr-reply').trigger('click')
  expect(box.element.value).toBe('')
})

it('目标已删除时仍能读原帖，不把楼中楼 id 当成父楼层', async () => {
  vi.spyOn(commands, 'getComments').mockResolvedValue({
    status: 'error',
    error: { kind: 'api', code: 29, message: 'floor not exist' }
  })
  const getPosts = vi.spyOn(commands, 'getPosts')
  const { host, active } = reader({ view: 'thread', threadId: 1, commentId: 9001 })
  active.value = true
  await flushPromises()
  expect(host.text()).toContain('这条回复所在的楼层已不存在')
  expect(getPosts.mock.calls.map((args) => args[6])).toEqual([null])
  expect(host.find('#floor-101').exists()).toBe(true)
  expect(ui.modal).toBeNull()
})

it('网络超时可以重新定位，不会误报为删除', async () => {
  const context = await commentContext()
  vi.spyOn(commands, 'getComments')
    .mockResolvedValueOnce({ status: 'error', error: { kind: 'network', code: null, message: '超时' } })
    .mockResolvedValue({ status: 'ok', data: context })
  const { host, active } = reader({ view: 'thread', threadId: 1, commentId: 9001 })
  active.value = true
  await flushPromises()
  expect(host.text()).toContain('无法定位回复')
  await host.get('.th-prev button').trigger('click')
  await flushPromises()
  expect(ui.modal).toMatchObject({ postId: 102, highlightId: 9001 })
})

it('搜索结果全部被屏蔽时解释原因，移除屏蔽后恢复原结果', async () => {
  settings.blockKeywords = ['康康']
  const search = mount(SearchView, { props: { route: { view: 'search', q: '康康', cat: 'all' } } })
  await flushPromises()
  expect(search.get('.blocked-threads').text()).toContain('关键词屏蔽')
  expect(search.find('.post-card').exists()).toBe(false)
  settings.blockKeywords = []
  await nextTick()
  expect(search.find('.blocked-threads').exists()).toBe(false)
  expect(search.find('.post-card').exists()).toBe(true)
})
