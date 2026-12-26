import { beforeEach, describe, expect, it, vi } from 'vitest'
import { isUnexpectedApiError } from '../src/lib/diagnostics'
import { cardFromBrief, cardFromSearch, cardFromUserThread } from '../src/lib/models'
import { routeKey, ws } from '../src/stores/workspace.ts'

describe('workspace 路由与默认状态', () => {
  it('首页不预设频道，由登录态决定默认内容', () => {
    expect(ws.tabs[0]?.history[0]).toEqual({ view: 'home' })
  })

  it('routeKey 能区分 floor 与 section 等深链字段', () => {
    const a = routeKey({ view: 'thread', threadId: 100, floor: 5 })
    const b = routeKey({ view: 'thread', threadId: 100, floor: 20 })
    expect(a).not.toBe(b)

    const s1 = routeKey({ view: 'settings', section: 'appearance' })
    const s2 = routeKey({ view: 'settings', section: 'lab' })
    expect(s1).not.toBe(s2)
  })
})

describe('diagnostics 非预期错误分级', () => {
  it('排除未登录、参数校验、常规业务码与断网超时', () => {
    expect(isUnexpectedApiError({ kind: 'unauthorized', message: '未登录' })).toBe(false)
    expect(isUnexpectedApiError({ kind: 'api', message: '吧不存在' })).toBe(false)
    expect(isUnexpectedApiError({ kind: 'invalid_input', message: '参数错误' })).toBe(false)
    expect(isUnexpectedApiError({ kind: 'network', message: '请求超时 timeout' })).toBe(false)
    expect(isUnexpectedApiError({ kind: 'network', message: '连接失败 connect error' })).toBe(false)
  })

  it('收集 decode / storage / window / framework 与异常 network 错误', () => {
    expect(isUnexpectedApiError({ kind: 'decode', message: 'FrsPageResIdl decode error' })).toBe(true)
    expect(isUnexpectedApiError({ kind: 'storage', message: 'keyring write error' })).toBe(true)
    expect(isUnexpectedApiError({ kind: 'window', message: 'create failed' })).toBe(true)
    expect(isUnexpectedApiError({ kind: 'invalid_url', message: 'blocked url' })).toBe(true)
    expect(isUnexpectedApiError({ kind: 'framework', message: 'invoke failed' })).toBe(true)
    expect(isUnexpectedApiError({ kind: 'network', message: 'HTTP 502 Bad Gateway' })).toBe(true)
  })
})

describe('settings 实验室默认开关与深浅色圆形扩散切换', () => {
  beforeEach(() => {
    vi.resetModules()
    const storage = new Map<string, string>()
    vi.stubGlobal('localStorage', {
      getItem: (k: string) => storage.get(k) ?? null,
      setItem: (k: string, v: string) => {
        storage.set(k, v)
      },
      removeItem: (k: string) => {
        storage.delete(k)
      }
    })
    vi.stubGlobal('window', {
      innerWidth: 1280,
      innerHeight: 800,
      matchMedia: () => ({
        matches: false,
        addEventListener: () => undefined
      })
    })
  })

  it('labPosting 默认关闭且不继承旧版 enableReply', async () => {
    localStorage.setItem('unitieba.settings.v1', JSON.stringify({ enableReply: true }))
    const { settings } = await import('../src/stores/settings.ts')
    expect(settings.labPosting).toBe(false)
  })

  it('跟随系统时阅读底色一同切换，手动选定主题后忽略系统变化', async () => {
    const listeners = new EventTarget()
    vi.stubGlobal('window', { matchMedia: () => listeners })
    localStorage.setItem('unitieba.settings.v1', JSON.stringify({ theme: 'system', paper: 'gray' }))
    const { settings, ACCENT_PRESETS } = await import('../src/stores/settings.ts')
    const root = document.documentElement
    const change = (matches: boolean) => listeners.dispatchEvent(Object.assign(new Event('change'), { matches }))
    change(true)
    expect(root.dataset.theme).toBe('dark')
    expect(root.style.getPropertyValue('--paper-accent-rgb')).toBe(ACCENT_PRESETS[0]!.darkRgb)
    change(false)
    expect(root.dataset.theme).toBe('light')
    expect(root.style.getPropertyValue('--paper-accent-rgb')).toBe(ACCENT_PRESETS[0]!.rgb)
    settings.theme = 'light'
    change(true)
    expect(root.dataset.theme).toBe('light')
    expect(root.dataset.paper).toBe('gray')
  })

  it('支持 View Transitions 时：浅→深扩张 new(root)，深→浅收缩 old(root)', async () => {
    const animateMock = vi.fn()
    const classSet = new Set<string>()
    const fakeRoot = {
      dataset: {} as Record<string, string>,
      style: { setProperty: vi.fn() },
      classList: {
        toggle: (cls: string, force?: boolean) => {
          if (force) classSet.add(cls)
          else classSet.delete(cls)
        },
        remove: (cls: string) => classSet.delete(cls),
        contains: (cls: string) => classSet.has(cls)
      },
      animate: animateMock
    }
    vi.stubGlobal('document', {
      documentElement: fakeRoot,
      startViewTransition: (cb: () => void) => {
        cb()
        return { ready: Promise.resolve(), finished: Promise.resolve() }
      }
    })

    const { settings, toggleTheme } = await import('../src/stores/settings.ts')
    expect(settings.theme).toBe('light')

    toggleTheme({ x: 900, y: 20 })
    await Promise.resolve()
    await Promise.resolve()
    expect(settings.theme).toBe('dark')
    expect(animateMock).toHaveBeenCalledTimes(1)
    expect(animateMock.mock.calls[0]?.[1]?.pseudoElement).toBe('::view-transition-new(root)')
    expect(fakeRoot.classList.contains('is-theme-to-light')).toBe(false)

    toggleTheme({ x: 900, y: 20 })
    await Promise.resolve()
    await Promise.resolve()
    expect(settings.theme).toBe('light')
    expect(animateMock).toHaveBeenCalledTimes(2)
    expect(animateMock.mock.calls[1]?.[1]?.pseudoElement).toBe('::view-transition-old(root)')
  })

  it('开启 prefers-reduced-motion 时直接降级切换主题不调用 View Transitions', async () => {
    const startViewTransition = vi.fn()
    vi.stubGlobal('window', {
      innerWidth: 1280,
      innerHeight: 800,
      matchMedia: (q: string) => ({
        matches: q.includes('reduce'),
        addEventListener: () => undefined
      })
    })
    vi.stubGlobal('document', {
      documentElement: {
        dataset: {} as Record<string, string>,
        style: { setProperty: vi.fn() },
        classList: { toggle: vi.fn(), remove: vi.fn() }
      },
      startViewTransition
    })

    const { settings, toggleTheme } = await import('../src/stores/settings.ts')
    toggleTheme({ x: 100, y: 10 })
    expect(settings.theme).toBe('dark')
    expect(startViewTransition).not.toHaveBeenCalled()
  })
})

describe('models 高清预览图映射', () => {
  it('优先把 originThumbnails / originImages 透传给大图查看与预览', () => {
    const briefCard = cardFromBrief(
      {
        id: 1,
        title: 't',
        replyNum: 0,
        viewNum: 0,
        agree: 0,
        isGood: false,
        isTop: false,
        createTime: 0,
        lastTime: 0,
        authorId: 1,
        authorName: 'u',
        authorPortrait: '',
        summary: 's',
        thumbnails: ['https://thumb.jpg'],
        originThumbnails: ['https://origin.jpg']
      },
      { id: 10, name: 'f', avatar: '' }
    )
    expect(briefCard.thumbnails).toEqual(['https://thumb.jpg'])
    expect(briefCard.originThumbnails).toEqual(['https://origin.jpg'])

    const searchCard = cardFromSearch({
      tid: 2,
      pid: 0,
      cid: 0,
      title: 's',
      content: 'c',
      createTime: 0,
      replyNum: 0,
      likeNum: 0,
      shareNum: 0,
      forumId: 1,
      forumName: 'f',
      author: { id: 1, name: 'u', nickName: 'u', portrait: '' },
      images: [{ smallPic: 'https://s.jpg', bigPic: 'https://b.jpg', originPic: 'https://o.jpg' }]
    })
    expect(searchCard.thumbnails).toEqual(['https://b.jpg'])
    expect(searchCard.originThumbnails).toEqual(['https://o.jpg'])

    const userCard = cardFromUserThread(
      {
        forumId: 1,
        forumName: 'f',
        threadId: 3,
        postId: 4,
        title: 'u',
        text: 'txt',
        images: ['https://b2.jpg'],
        originImages: ['https://o2.jpg'],
        replyNum: 0,
        viewNum: 0,
        shareNum: 0,
        agree: 0,
        createTime: 0,
        isThread: true,
        author: null,
        isSubPost: false
      },
      { id: 1, name: 'f', avatar: '' }
    )
    expect(userCard.thumbnails).toEqual(['https://b2.jpg'])
    expect(userCard.originThumbnails).toEqual(['https://o2.jpg'])
  })
})
