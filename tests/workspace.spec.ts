import { beforeEach, describe, expect, it } from 'vitest'
import { routeKey, ws, type Route } from '../src/stores/workspace.js'

// ws 是模块级单例，先快照初始状态，每个用例前恢复，避免用例间泄漏
const INITIAL_WS = JSON.parse(JSON.stringify(ws))

beforeEach(() => {
  Object.assign(ws, JSON.parse(JSON.stringify(INITIAL_WS)))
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
