import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { clearMocks } from '@tauri-apps/api/mocks'
import { commands } from '../src/bindings.ts'
import { installMockBackend } from '../src/dev/mock-backend.ts'
import { call } from '../src/lib/api.ts'
import { session } from '../src/stores/session.ts'
import { settings } from '../src/stores/settings.ts'
import { forumName, forumOf, library } from '../src/stores/library.ts'
import { closeCtx, ui } from '../src/stores/ui.ts'
import App from '../src/App.vue'
import HomeView from '../src/views/HomeView.vue'
import RecentForums from '../src/views/rails/RecentForums.vue'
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

it('没有最近访问时显示关注列表，签到状态就绪后只统计未签的吧', async () => {
  await flushPromises()
  library.followed = [1, 2]
  library.signed = null
  const rail = mount(RecentForums)
  expect(rail.find('.rp-forum').exists()).toBe(false)
  library.signed = [1]
  await flushPromises()
  expect(rail.get('.rp-title').text()).toContain('关注的吧')
  expect(rail.get('.rp-title').text()).toContain('一键签到 1')
  expect(rail.get('[data-id="1"] .signed').text()).toBe('已签')
  expect(rail.get('[data-id="2"] .rp-sign').text()).toBe('签到')
  expect(rail.find('[data-ctx-from="nav"]').exists()).toBe(false)
})

it('启动恢复最近访问后，左右侧栏首次右键都能打开对应吧的菜单，不改变访问记录', async () => {
  const recent = [
    { id: 782001, name: '一号', avatar: '' },
    { id: 782002, name: '二号', avatar: '' }
  ]
  const key = 'unitieba.recentForums.v2.101'
  session.ready = false
  localStorage.setItem(key, JSON.stringify(recent))
  session.ready = true
  const host = document.body.appendChild(document.createElement('div'))
  const app = mount(App, {
    attachTo: host,
    global: { stubs: { TitleBar: true, WorkStage: RecentForums, ModalHost: true, teleport: true } }
  })
  try {
    await flushPromises()
    for (const [selector, id] of [
      ['.rp-forum .av', 782001],
      ['.rp-forum[data-id="782002"] .grow', 782002],
      ['.rail-item[data-id="782002"]', 782002]
    ] as const) {
      expect(library.forums.has(id)).toBe(false)
      await app.get(selector).trigger('contextmenu')
      expect(ui.ctx).toMatchObject({ kind: 'forum', data: { id: String(id) } })
      expect(app.get('.ctx-menu').text()).toContain('在新标签页打开')
      expect(app.get('.ctx-menu').text()).toContain('从侧栏移除')
    }
    expect(library.recent).toEqual(recent)
    expect(forumName(782002)).toBe('二号')
    session.user = null
    expect(forumOf(782002)).toBeUndefined()
  } finally {
    closeCtx()
    host.remove()
    localStorage.removeItem(key)
  }
})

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
