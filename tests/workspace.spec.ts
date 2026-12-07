import { describe, expect, it } from 'vitest'
import { routeKey, ws } from '../src/stores/workspace.js'

describe('workspace store', () => {
  it('routeKey joins route fields into a stable key', () => {
    expect(routeKey(null)).toBe('')
    expect(routeKey({ view: 'home' })).toBe('home' + '|'.repeat(7))
    const a = { view: 'thread', threadId: 't-edg' }
    expect(routeKey(a)).toBe(routeKey({ view: 'thread', threadId: 't-edg' }))
    expect(routeKey(a)).not.toBe(routeKey({ view: 'thread', threadId: 't-xyz' }))
  })

  it('boots with a single home tab in the left pane', () => {
    expect(ws.tabs).toHaveLength(1)
    expect(ws.tabs[0].id).toBe('home')
    expect(ws.tabs[0].pane).toBe('left')
    expect(ws.tabs[0].history[0].view).toBe('home')
    expect(ws.split).toBe(false)
  })
})
