import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { clearMocks } from '@tauri-apps/api/mocks'
import { commands } from '../src/bindings.ts'
import { installMockBackend } from '../src/dev/mock-backend.ts'
import { call } from '../src/lib/api.ts'
import { session } from '../src/stores/session.ts'
import { settings } from '../src/stores/settings.ts'
import HomeView from '../src/views/HomeView.vue'
import LoadMore from '../src/components/ui/LoadMore.vue'

enableAutoUnmount(afterEach)
beforeEach(() => {
  installMockBackend()
  settings.rightRailCollapsed = true
  session.user = { uid: 101, name: '读者', portrait: '' }
  session.ready = true
})

afterEach(() => {
  session.user = null
  session.ready = false
  clearMocks()
})

const emptyBatch = { items: [], page: { hasMore: true, pageTag: '', requestUnix: 0 } }

it('推荐中间一整页被过滤后继续加载，后续页码不重复', async () => {
  const { items } = await call(commands.getPersonalized(1, false))
  const get = vi
    .spyOn(commands, 'getPersonalized')
    .mockResolvedValueOnce({ status: 'ok', data: { ...emptyBatch, items: items.slice(0, 1) } })
    .mockResolvedValueOnce({ status: 'ok', data: emptyBatch })
    .mockResolvedValueOnce({ status: 'ok', data: { ...emptyBatch, items: items.slice(1, 2) } })
    .mockResolvedValueOnce({
      status: 'ok',
      data: { ...emptyBatch, items: items.slice(2, 3), page: { ...emptyBatch.page, hasMore: false } }
    })
  const view = mount(HomeView, { props: { route: { view: 'home', channel: 'recommended' } } })
  await flushPromises()
  expect(view.findAll('.post-card')).toHaveLength(1)
  for (const count of [2, 3]) {
    view.getComponent(LoadMore).vm.$emit('more')
    await flushPromises()
    expect(view.findAll('.post-card')).toHaveLength(count)
  }
  expect(get.mock.calls.map(([page]) => page)).toEqual([1, 2, 3, 4])
  expect(view.getComponent(LoadMore).props('state')).toBe('end')
})

it('连续推荐空页最多补取两次，防止无限加载', async () => {
  const get = vi.spyOn(commands, 'getPersonalized').mockResolvedValue({ status: 'ok', data: emptyBatch })
  const view = mount(HomeView, { props: { route: { view: 'home', channel: 'recommended' } } })
  await flushPromises()
  expect(get).toHaveBeenCalledTimes(3)
  expect(view.text()).toContain('这里还没有内容')
})

it('关注流补取使用服务端游标，游标未推进则停止', async () => {
  const get = vi.spyOn(commands, 'getUserlike').mockResolvedValue({
    status: 'ok',
    data: { items: [], page: { hasMore: true, pageTag: 'next', requestUnix: 123 } }
  })
  mount(HomeView, { props: { route: { view: 'home', channel: 'following' } } })
  await flushPromises()
  expect(get.mock.calls).toEqual([
    ['', 0],
    ['next', 123]
  ])
})
