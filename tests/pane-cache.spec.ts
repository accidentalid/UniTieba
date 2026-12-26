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

const events = vi.hoisted(() => ({ mounted: [] as number[], removed: [] as number[] }))
vi.mock('../src/views/index.ts', async () => {
  const { defineComponent, h, onUnmounted } = await import('vue')
  const page = defineComponent({
    props: { route: { type: Object as PropType<Route>, required: true } },
    setup(props) {
      const id = props.route.threadId ?? 0
      events.mounted.push(id)
      onUnmounted(() => events.removed.push(id))
      return () => h('article', String(id))
    }
  })
  return { VIEWS: { home: page, thread: page } }
})

const initial = structuredClone(toRaw(ws))
enableAutoUnmount(afterEach)
beforeEach(() => {
  vi.useFakeTimers()
  Object.assign(ws, structuredClone(initial))
  events.mounted.length = events.removed.length = 0
})
afterEach(() => {
  vi.useRealTimers()
})

it('关闭前台和后台标签都会立即卸载，关闭之后不会重新写入滚动位置', async () => {
  const host = mount(PaneHost, { props: { pane: 'left' } })
  const first = createTab('left', { view: 'thread', threadId: 1 })!
  await nextTick()
  const second = createTab('left', { view: 'thread', threadId: 2 })!
  await nextTick()
  closeTab(first.id)
  await nextTick()
  expect(events.removed).toEqual([1])
  host.get('.pane-scroll').element.scrollTop = 650
  closeTab(second.id)
  await nextTick()
  expect(events.removed).toEqual([1, 2])
  expect(loadScroll(second.id, current(second)!)).toBe(0)
  expect(host.get('article').text()).toBe('0')
})

it('闲置计时从切走开始，历史页到期回收，仍打开的帖子可原样切回', async () => {
  const host = mount(PaneHost, { props: { pane: 'left' } })
  navigate({ view: 'thread', threadId: 1 })
  await nextTick()
  const second = createTab('left', { view: 'thread', threadId: 2 })!
  await nextTick()
  await vi.advanceTimersByTimeAsync(10 * 60_000)
  expect(events.removed).toEqual([0])
  activateTab('home')
  await nextTick()
  expect(host.get('article').text()).toBe('1')
  expect(events.mounted).toEqual([0, 1, 2])
  back()
  await nextTick()
  await vi.advanceTimersByTimeAsync(10 * 60_000 - 1)
  expect(events.removed).toEqual([0])
  await vi.advanceTimersByTimeAsync(1)
  expect(events.removed).toEqual([0, 1])
  activateTab(second.id)
  await nextTick()
  expect(host.get('article').text()).toBe('2')
  expect(events.mounted).toEqual([0, 1, 2, 0])
})

it('每窗格至多留六个闲置页面，前进历史被替换时及时卸载', async () => {
  const host = mount(PaneHost, { props: { pane: 'left' } })
  for (let threadId = 1; threadId <= 8; threadId++) {
    navigate({ view: 'thread', threadId })
    await nextTick()
  }
  expect(events.removed).toEqual([0, 1])
  const previous = current(activeTab('left'))!
  host.get('.pane-scroll').element.scrollTop = 240
  back()
  await nextTick()
  expect(loadScroll('home', previous)).toBe(240)
  navigate({ view: 'thread', threadId: 9 })
  await nextTick()
  expect(events.removed).toContain(8)
  expect(loadScroll('home', previous)).toBe(0)
  expect(activeTab('left')?.id).toBe('home')
})
