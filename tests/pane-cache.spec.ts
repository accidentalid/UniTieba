import { enableAutoUnmount, mount } from '@vue/test-utils'
import { nextTick, toRaw, type PropType } from 'vue'
import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import PaneHost from '../src/components/shell/PaneHost.vue'
import {
  activateTab,
  activeTab,
  back,
  closeTab,
  createTab,
  current,
  loadScroll,
  navigate,
  type Route,
  ws
} from '../src/stores/workspace.ts'

vi.mock('../src/views/index.ts', async () => {
  const { defineComponent, h } = await import('vue')
  const page = defineComponent({
    props: { route: { type: Object as PropType<Route>, required: true } },
    setup(props) {
      return () => h('article', String(props.route.threadId ?? 0))
    }
  })
  return { VIEWS: { home: page, thread: page } }
})

const initial = structuredClone(toRaw(ws))
enableAutoUnmount(afterEach)
beforeEach(() => {
  vi.useFakeTimers()
  Object.assign(ws, structuredClone(initial))
})
afterEach(() => {
  vi.useRealTimers()
})

it('关闭前台或后台标签后，旧标签的滚动位置都不会写回', async () => {
  const host = mount(PaneHost, { props: { pane: 'left' } })
  const first = createTab('left', { view: 'thread', threadId: 1 })!
  await nextTick()
  host.get('.pane-scroll').element.scrollTop = 120
  const second = createTab('left', { view: 'thread', threadId: 2 })!
  await nextTick()
  expect(loadScroll(first.id, current(first)!)).toBe(120)
  closeTab(first.id)
  await nextTick()
  expect(loadScroll(first.id, current(first)!)).toBe(0)
  host.get('.pane-scroll').element.scrollTop = 650
  closeTab(second.id)
  await nextTick()
  expect(loadScroll(second.id, current(second)!)).toBe(0)
  expect(host.get('article').text()).toBe('0')
})

it('切换标签或后退时可以复用原页面，不因闲置十分钟或超过六个后台页而重载', async () => {
  const host = mount(PaneHost, { props: { pane: 'left' } })
  const home = host.get('article').element
  navigate({ view: 'thread', threadId: 1 })
  await nextTick()
  const first = host.get('article').element
  for (let threadId = 2; threadId <= 9; threadId++) {
    createTab('left', { view: 'thread', threadId })
    await nextTick()
  }
  await vi.advanceTimersByTimeAsync(20 * 60_000)
  activateTab('home')
  await nextTick()
  expect(host.get('article').element).toBe(first)
  back()
  await nextTick()
  expect(host.get('article').element).toBe(home)
})

it('前进历史被替换时只清除失效路由的滚动位置', async () => {
  const host = mount(PaneHost, { props: { pane: 'left' } })
  navigate({ view: 'thread', threadId: 1 })
  await nextTick()
  const previous = current(activeTab('left'))!
  host.get('.pane-scroll').element.scrollTop = 240
  back()
  await nextTick()
  expect(loadScroll('home', previous)).toBe(240)
  navigate({ view: 'thread', threadId: 2 })
  await nextTick()
  expect(loadScroll('home', previous)).toBe(0)
  expect(activeTab('left')?.id).toBe('home')
})
