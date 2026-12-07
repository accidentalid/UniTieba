import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { ui, togglePopover, openModal, closeModal, openCtx, closeCtx, closeOverlays, toast } from '../src/stores/ui'

// ui store 是模块级单例，每个用例前恢复初始状态避免用例间泄漏。
// 每次都返回新对象：toasts 数组若被共享，一个用例中途失败会污染后面的用例。
function resetUi(): void {
  Object.assign(ui, {
    popover: null,
    modal: null,
    ctx: null,
    toasts: [],
    loading: false,
    loadingText: '',
    refreshing: false,
    hoverPreview: null,
    searchFocus: 0,
    appWidth: 1280,
    loggedOut: false
  })
}

beforeEach(resetUi)

describe('togglePopover', () => {
  it('打开指定弹层，再次调用同一个则关闭', () => {
    togglePopover('tabs')
    expect(ui.popover).toBe('tabs')
    togglePopover('tabs')
    expect(ui.popover).toBe(null)
  })

  it('弹层之间互斥：切换到新弹层会顶掉旧弹层', () => {
    togglePopover('tabs')
    togglePopover('notifications')
    expect(ui.popover).toBe('notifications')
    togglePopover('split')
    expect(ui.popover).toBe('split')
  })
})

describe('closeOverlays', () => {
  const ctxEvent = (x = 30, y = 40) => new MouseEvent('contextmenu', { clientX: x, clientY: y })

  it('无弹层时返回 false', () => {
    expect(closeOverlays()).toBe(false)
    expect(ui.popover).toBe(null)
    expect(ui.modal).toBe(null)
    expect(ui.ctx).toBe(null)
  })

  it('有关闭任何一层时返回 true，并清空该层状态', () => {
    openCtx('thread', ctxEvent(), { id: 't-edg' })
    expect(ui.ctx?.kind).toBe('thread')
    expect(closeOverlays()).toBe(true)
    expect(ui.ctx).toBe(null)

    togglePopover('tabs')
    expect(closeOverlays()).toBe(true)
    expect(ui.popover).toBe(null)

    openModal('login')
    expect(closeOverlays()).toBe(true)
    expect(ui.modal).toBe(null)
  })

  it('多层同时存在时一次全部关闭，返回 true', () => {
    openCtx('forum', ctxEvent(), { id: 'csgo' })
    togglePopover('notifications')
    openModal('share', { threadId: 't-edg' })
    expect(closeOverlays()).toBe(true)
    expect(ui.ctx).toBe(null)
    expect(ui.popover).toBe(null)
    expect(ui.modal).toBe(null)
    expect(closeOverlays()).toBe(false)
  })
})

describe('openModal / closeModal / openCtx / closeCtx', () => {
  it('openModal 合并 props，closeModal 清空', () => {
    openModal('share', { threadId: 't-edg' })
    expect(ui.modal).toEqual({ type: 'share', threadId: 't-edg' })
    closeModal()
    expect(ui.modal).toBe(null)
  })

  it('openCtx 记录坐标并关闭已打开的弹层', () => {
    togglePopover('tabs')
    openCtx('tab', new MouseEvent('contextmenu', { clientX: 11, clientY: 22 }), { id: 'home' })
    expect(ui.ctx).toEqual({ kind: 'tab', x: 11, y: 22, data: { id: 'home' } })
    expect(ui.popover).toBe(null)
    closeCtx()
    expect(ui.ctx).toBe(null)
  })
})

describe('toast', () => {
  beforeEach(() => {
    vi.useFakeTimers()
  })
  afterEach(() => {
    // 清掉还没到点的定时器，再换回真实时钟
    vi.clearAllTimers()
    vi.useRealTimers()
  })

  it('入队并在默认时长后自动移除', () => {
    toast('已保存')
    expect(ui.toasts).toHaveLength(1)
    expect(ui.toasts[0]?.text).toBe('已保存')
    expect(ui.toasts[0]?.icon).toBe('checkCircle')

    vi.advanceTimersByTime(2399)
    expect(ui.toasts).toHaveLength(1)
    vi.advanceTimersByTime(1)
    expect(ui.toasts).toHaveLength(0)
  })

  it('支持自定义时长与图标，多条 toast 各自独立计时', () => {
    toast('短提示', { duration: 1000 })
    toast('图标提示', { icon: 'bellOff' }) // 默认 2400ms
    expect(ui.toasts.map((t) => t.text)).toEqual(['短提示', '图标提示'])

    vi.advanceTimersByTime(1000)
    expect(ui.toasts.map((t) => t.text)).toEqual(['图标提示'])

    vi.advanceTimersByTime(1400)
    expect(ui.toasts).toHaveLength(0)
  })
})
