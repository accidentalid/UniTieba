import { nextTick } from 'vue'
import { mount, flushPromises } from '@vue/test-utils'
import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import { clearMocks } from '@tauri-apps/api/mocks'
import { commands } from '../src/bindings.ts'
import { installMockBackend } from '../src/dev/mock-backend.ts'
import { session } from '../src/stores/session.ts'
import { settings } from '../src/stores/settings.ts'
import { clearHistory, history, rememberForum } from '../src/stores/library.ts'
import { clearReplyDrafts, useReplyDraft } from '../src/stores/replyDrafts.ts'
import { closeModal, closeOverlays, ui } from '../src/stores/ui.ts'
import { activeRoute, ws, type Route } from '../src/stores/workspace.ts'
import { fetchMiniPage } from '../src/mini/data.ts'
import { mergeItems, TO_MAIN, type ChildMessage } from '../src/mini/model.ts'

// 用具名窗口的事件模拟两个 WebView，不连接系统登录态或网络。
const bus = vi.hoisted(() => new Map<string, (event: { payload: unknown }) => void>())
const requests = vi.hoisted(() => [] as ChildMessage[])
const focus = vi.hoisted(() => vi.fn())
vi.mock('@tauri-apps/api/core', async (original) => ({
  ...(await original<typeof import('@tauri-apps/api/core')>()),
  isTauri: () => true
}))
vi.mock('@tauri-apps/api/window', () => ({
  getCurrentWindow: () => ({
    show: async () => {},
    unminimize: async () => {},
    setFocus: focus,
    isAlwaysOnTop: async () => false,
    setAlwaysOnTop: async () => {}
  })
}))
vi.mock('@tauri-apps/api/event', () => ({
  listen: async (name: string, fn: (event: { payload: unknown }) => void, options: { target: string }) => {
    const key = options.target + '/' + name
    bus.set(key, fn)
    return () => bus.delete(key)
  },
  emitTo: async (target: string, name: string, payload: unknown) => {
    const copy = JSON.parse(JSON.stringify(payload))
    if (target === 'main' && name === TO_MAIN) requests.push(copy)
    bus.get(target + '/' + name)?.({ payload: copy })
  }
}))

beforeEach(() => {
  installMockBackend()
  Object.defineProperty(navigator, 'userAgent', { configurable: true, value: 'Windows NT 10.0' })
})

afterEach(() => {
  bus.clear()
  requests.length = 0
  focus.mockClear()
  closeOverlays()
  clearReplyDrafts()
  clearMocks()
  vi.restoreAllMocks()
  settings.incognito = false
  settings.labPosting = false
  session.user = null
  session.ready = false
  session.epoch = 0
  Reflect.deleteProperty(navigator, 'userAgent')
})

it('按 pid 定位后重新拉整页，保留前后翻页游标与去重', async () => {
  const sample = await commands.getPosts(1, 1, 30, 'asc', false, false, null)
  if (sample.status !== 'ok') throw Error('mock unavailable')
  const data = {
    ...sample.data,
    page: { ...sample.data.page, currentPage: 3, totalPage: 6, hasMore: true, hasPrev: true }
  }
  const posts = vi.spyOn(commands, 'getPosts').mockResolvedValue({ status: 'ok', data })
  const result = await fetchMiniPage({ route: { kind: 'thread', tid: 1, postId: 108 } })
  expect(posts.mock.calls.map((args) => [args[1], args[6]])).toEqual([
    [1, 108],
    [3, null]
  ])
  expect(result.next?.page).toBe(4)
  expect(result.previous?.page).toBe(2)
  expect(mergeItems(result.items, result.items)).toEqual(result.items)
})

it('Windows 仅首页、能解析吧名的单个吧和帖子可进入迷你窗', async () => {
  const { miniSupported, canUseMini, routeForMini, openMini } = await import('../src/mini/host.ts')
  const open = vi.spyOn(commands, 'openMiniWindow').mockResolvedValue({ status: 'ok', data: null })
  expect(miniSupported).toBe(true)
  const unsupported: (Route | null)[] = [
    null,
    { view: 'newtab' },
    { view: 'forums' },
    { view: 'search', q: '示例' },
    { view: 'reading' },
    { view: 'profile' },
    { view: 'settings' },
    { view: 'thread' },
    { view: 'bar', forumId: 98765 }
  ]
  for (const route of unsupported) {
    expect(canUseMini(route)).toBe(false)
    expect(routeForMini(route)).toBeNull()
  }
  await openMini(null)
  expect(open).not.toHaveBeenCalled()

  rememberForum({ id: 47, name: '旅行', avatar: '' })
  const supported = [
    [
      { view: 'home', channel: 'hot' },
      { kind: 'feed', channel: 'hot' }
    ],
    [
      { view: 'bar', forumId: 47 },
      { kind: 'forum', name: '旅行' }
    ],
    [
      { view: 'bar', forumName: '旅行' },
      { kind: 'forum', name: '旅行' }
    ],
    [
      { view: 'thread', threadId: 4, postId: 405 },
      { kind: 'thread', tid: 4, postId: 405 }
    ]
  ] as const
  for (const [route, expected] of supported) {
    expect(canUseMini(route)).toBe(true)
    const target = routeForMini(route)
    expect(target).toMatchObject(expected)
    await openMini(target)
  }
  expect(open).toHaveBeenCalledTimes(supported.length)
})

async function mountReader() {
  const { installMiniHost, openMini } = await import('../src/mini/host.ts')
  const { default: MiniApp } = await import('../src/mini/MiniApp.vue')
  const open = vi.spyOn(commands, 'openMiniWindow').mockResolvedValue({ status: 'ok', data: null })
  session.ready = true
  await nextTick()
  clearHistory()
  const stop = installMiniHost()
  expect(stop).toBeDefined()
  await openMini({ kind: 'thread', tid: 1 })
  expect(open).toHaveBeenCalledOnce()
  const view = mount(MiniApp, { attachTo: document.body })
  return { view, stop, openMini }
}

it('贴边唤醒按原生窗口的左右方向展开，保留阅读位置且只播放一次', async () => {
  const { view, stop } = await mountReader()
  try {
    await flushPromises()
    const emit = bus.get('mini/mini-docked')!
    const frame = view.get('.mini-frame')
    const shell = view.get('.mini-shell')
    const list = view.get<HTMLElement>('[data-mini-scroll]').element
    Object.defineProperty(list, 'clientHeight', { configurable: true, value: 420 })
    expect(shell.attributes('data-edge')).toBeUndefined()
    for (const edge of ['left', 'right']) {
      list.scrollTop = 176
      window.dispatchEvent(new Event('pagehide'))
      emit({ payload: { docked: true, edge } })
      await nextTick()
      expect(shell.classes()).toContain('is-docked')
      expect(shell.attributes('data-edge')).toBe(edge)
      expect(view.find('.grip').exists()).toBe(true)
      list.scrollTop = 0
      emit({ payload: { docked: false, edge } })
      await flushPromises()
      expect(list.scrollTop).toBe(176)
      expect(shell.classes()).not.toContain('is-docked')
      expect(shell.attributes('data-edge')).toBe(edge)
      expect(view.find('.grip').exists()).toBe(false)
      await frame.trigger('animationend')
      expect(shell.attributes('data-edge')).toBeUndefined()
    }
    expect(requests.filter((msg) => msg.type === 'load')).toHaveLength(1)
  } finally {
    view.unmount()
    stop?.()
  }
})

it('楼层保留行内贴吧表情，普通配图单独折叠，加载失败可降级', async () => {
  const sample = await commands.getPosts(1, 1, 30, 'asc', false, false, null)
  if (sample.status !== 'ok') throw Error('mock unavailable')
  const { thread, posts } = sample.data
  const first = posts[0]!
  first.contents = [
    { type: 'text', text: '前' },
    { type: 'emoji', id: 'image_emoticon', desc: '呵呵' },
    { type: 'text', text: '后#(汗)#(原样保留)' },
    { type: 'emoji', id: 'unknown', desc: '未知表情' }
  ]
  const photo = {
    type: 'image' as const,
    url720: 'https://img.example/720',
    url960: 'https://img.example/960',
    urlOrigin: 'https://img.example/original',
    originSize: 0,
    showWidth: 0,
    showHeight: 0,
    hash: ''
  }
  // 有些响应只在主题的首楼内容里带图，不能把它补到其他楼层。
  thread.contents = [photo, { ...photo, url720: 'https://img.example/second' }]
  vi.spyOn(commands, 'getPosts').mockResolvedValue(sample)
  const { view, stop } = await mountReader()
  try {
    await flushPromises()
    const floor = view.get('article.reading')
    const emojis = floor.findAll('.body img.rich-emoji')
    expect(emojis.map((el) => el.attributes('alt'))).toEqual(['[呵呵]', '[汗]'])
    expect(emojis[0]!.attributes('src')).toMatch(/image_emoticon1\.png$/)
    expect(emojis[1]!.attributes('src')).toMatch(/image_emoticon8\.png$/)
    expect(floor.get('.body').text()).toContain('后#(原样保留)[未知表情]')
    await emojis[0]!.trigger('error')
    expect(floor.get('.body').text()).toContain('前[呵呵]后')
    const toggle = floor.get('.images')
    expect(toggle.text()).toContain('查看 2 张图片')
    expect(view.findAll('.images')).toHaveLength(1)
    expect(floor.find('.pictures').exists()).toBe(false)
    await toggle.trigger('click')
    expect(floor.findAll('.pictures img')).toHaveLength(2)
    for (const url of [photo.url720, photo.url960, photo.urlOrigin]) {
      const image = floor.get('.pictures img')
      expect(image.attributes('src')).toBe(url)
      await image.trigger('error')
    }
    await floor.get('.pictures button').trigger('click')
    expect(floor.get('.pictures img').attributes('src')).toBe(photo.url720)
    await toggle.trigger('click')
    expect(floor.find('.pictures').exists()).toBe(false)
    expect(floor.findAll('.body img.rich-emoji')).toHaveLength(1)
  } finally {
    view.unmount()
    stop?.()
  }
})

it('在选区插入贴吧表情并同步草稿，文字混排与纯表情都按贴吧编码提交', async () => {
  settings.labPosting = true
  session.user = { uid: 439, name: '测试用户', portrait: '' }
  session.epoch++
  const post = vi.spyOn(commands, 'addPost').mockResolvedValue({
    status: 'ok',
    data: { kind: 'posted', threadId: 1, postId: 105, notice: '', freshTbs: null }
  })
  const { view, stop } = await mountReader()
  try {
    await flushPromises()
    const input = view.get<HTMLTextAreaElement>('.mini-reply textarea')
    const draft = useReplyDraft(() => '1')
    await input.setValue('看这里帖')
    input.element.setSelectionRange(1, 3)
    for (const expected of ['看#(滑稽)帖', '#(滑稽)']) {
      await view.get('.mini-reply .emo-anchor > button').trigger('click')
      await view.get('.mini-reply .emo-cell[title="滑稽"]').trigger('click')
      await flushPromises()
      expect(input.element.value).toBe(expected)
      expect(input.element.selectionStart).toBe(expected.indexOf(')') + 1)
      expect(draft.text.value).toBe(expected)
      await input.trigger('keydown', { key: 'Enter', ctrlKey: true })
      await flushPromises()
      expect(post).toHaveBeenLastCalledWith(expect.objectContaining({ content: expected, threadId: 1 }), null)
      expect(draft.text.value).toBe('')
    }
    expect(post).toHaveBeenCalledTimes(2)
  } finally {
    view.unmount()
    stop?.()
  }
})

it('主窗口统一接收请求、同步阅读历史、定位返回、切换无痕后拒绝旧事件', async () => {
  const { view, stop, openMini } = await mountReader()
  try {
    await flushPromises()
    expect(view.find('article.reading').exists()).toBe(true)
    expect(view.find('textarea').exists()).toBe(false)
    expect(history.value[0]?.tid).toBe(1)
    const load = requests.find((msg) => msg.type === 'load')
    if (!load) throw Error('未收到迷你窗加载请求')
    const progress = (seq: number, postId: number) => {
      const payload: ChildMessage = { type: 'progress', epoch: load.epoch, tid: 1, postId, floor: postId - 100, seq }
      bus.get('main/' + TO_MAIN)?.({ payload })
    }
    progress(2, 103)
    progress(1, 102)
    expect(history.value[0]?.postId).toBe(103)
    await openMini({ kind: 'thread', tid: 1, postId: 103 })
    await flushPromises()
    await view.get('[title="在主窗口继续"]').trigger('click')
    await flushPromises()
    expect(activeRoute(ws.focused)).toMatchObject({ view: 'thread', threadId: 1, postId: 103 })
    expect(focus).toHaveBeenCalled()
    settings.incognito = true
    await flushPromises()
    progress(3, 104)
    expect(history.value[0]?.postId).toBe(103)
    expect(view.findAll('.story').length).toBeGreaterThan(0)
    expect(view.find('.list img').exists()).toBe(false)
    await view.get('.images').trigger('click')
    expect(view.find('.pictures img').exists()).toBe(true)
    await view.get('.story').trigger('click')
    await flushPromises()
    expect(view.find('article.reading').exists()).toBe(true)
    expect(history.value[0]?.postId).toBe(103)
  } finally {
    view.unmount()
    stop?.()
  }
})

it('迷你窗实时跟随实验室开关，登录后与主窗共享文字草稿，失败保留、成功清除', async () => {
  settings.labPosting = false
  const post = vi
    .spyOn(commands, 'addPost')
    .mockResolvedValueOnce({ status: 'error', error: { kind: 'network', code: null, message: '测试断网' } })
    .mockResolvedValue({
      status: 'ok',
      data: { kind: 'posted', threadId: 1, postId: 105, notice: '', freshTbs: null }
    })
  const { view, stop } = await mountReader()
  try {
    await flushPromises()
    expect(view.find('article.reading').exists()).toBe(true)
    expect(view.find('.mini-reply').exists()).toBe(false)
    settings.labPosting = true
    await flushPromises()
    expect(view.find('textarea').exists()).toBe(false)
    const login = view.get('.mini-reply button')
    expect(login.text()).toContain('登录')
    await login.trigger('click')
    await flushPromises()
    expect(ui.modal?.type).toBe('login')
    expect(focus).toHaveBeenCalled()
    expect(post).not.toHaveBeenCalled()
    closeOverlays()

    session.user = { uid: 439, name: '测试用户', portrait: '' }
    session.epoch++
    await flushPromises()
    expect(view.find('article.reading').exists()).toBe(true)
    const main = useReplyDraft(() => '1')
    main.text.value = '主窗写的草稿'
    await flushPromises()
    const input = () => view.get<HTMLTextAreaElement>('.mini-reply textarea')
    const send = () => view.get<HTMLButtonElement>('.reply-row .btn-primary')
    expect(input().element.value).toBe(main.text.value)
    await input().setValue('   ')
    expect(send().element.disabled).toBe(true)
    const text = '迷你窗继续编辑'
    await input().setValue(text)
    await flushPromises()
    expect(main.text.value).toBe(text)
    expect(post).not.toHaveBeenCalled()

    await send().trigger('click')
    await flushPromises()
    expect(post).toHaveBeenCalledExactlyOnceWith(
      expect.objectContaining({ threadId: 1, target: 'thread', content: text }),
      null
    )
    expect(view.get('.reply-notice').text()).toContain('测试断网')
    expect(main.text.value).toBe(text)
    expect(input().element.value).toBe(text)
    await input().trigger('keydown', { key: 'Enter', ctrlKey: true })
    await flushPromises()
    expect(post).toHaveBeenCalledTimes(2)
    expect(main.text.value).toBe('')
    expect(input().element.value).toBe('')
    expect(send().element.disabled).toBe(true)

    // 开关关闭前已发出的消息可能晚到。主窗口也必须拒绝，不只隐藏输入框。
    const reply = requests.find((msg) => msg.type === 'reply')
    if (reply?.type !== 'reply') throw Error('未收到迷你窗发送请求')
    main.text.value = text
    await flushPromises()
    settings.labPosting = false
    await flushPromises()
    expect(view.find('.mini-reply').exists()).toBe(false)
    bus.get('main/' + TO_MAIN)?.({ payload: reply })
    await flushPromises()
    expect(post).toHaveBeenCalledTimes(2)
    expect(main.text.value).toBe(text)
  } finally {
    view.unmount()
    stop?.()
  }
})

it.each(['完成验证', '关闭验证弹窗', '关闭实验室开关'])('迷你窗回复需要验证时，主窗口处理%s', async (action) => {
  settings.labPosting = true
  session.user = { uid: 439, name: '测试用户', portrait: '' }
  session.epoch++
  const challenge = { vcodeMd5: 'mock-id', vcodeType: 'mock-type', picUrl: 'https://example.invalid/test', extra: null }
  const post = vi
    .spyOn(commands, 'addPost')
    .mockResolvedValueOnce({
      status: 'ok',
      data: {
        kind: 'verificationRequired',
        verification: 'captcha',
        captcha: challenge,
        code: 5,
        message: '请完成验证',
        freshTbs: null
      }
    })
    .mockResolvedValue({
      status: 'ok',
      data: { kind: 'posted', threadId: 1, postId: 105, notice: '', freshTbs: null }
    })
  const { view, stop } = await mountReader()
  try {
    await flushPromises()
    const main = useReplyDraft(() => '1')
    const original = '提交时的内容'
    await view.get('.mini-reply textarea').setValue(original)
    await view.get('.reply-row .btn-primary').trigger('click')
    await flushPromises()
    expect(post).toHaveBeenCalledExactlyOnceWith(expect.objectContaining({ content: original, threadId: 1 }), null)
    expect(ui.modal).toMatchObject({ type: 'miniCaptcha', challenge })
    expect(focus).toHaveBeenCalled()
    expect(main.text.value).toBe(original)
    const submit = ui.modal?.onSubmit
    if (typeof submit !== 'function') throw Error('缺少验证回调')

    if (action === '完成验证') {
      main.text.value = '验证期间主窗口另写的新草稿'
      await flushPromises()
      submit('mock-code')
      await flushPromises()
      expect(post).toHaveBeenCalledTimes(2)
      expect(post).toHaveBeenLastCalledWith(post.mock.calls[0]![0], {
        vcode: 'mock-code',
        vcodeMd5: challenge.vcodeMd5,
        vcodeType: challenge.vcodeType
      })
      expect(main.text.value).toBe('验证期间主窗口另写的新草稿')
      expect(view.get<HTMLTextAreaElement>('.mini-reply textarea').element.value).toBe(main.text.value)
    } else {
      if (action === '关闭验证弹窗') closeModal()
      else settings.labPosting = false
      await flushPromises()
      expect(ui.modal).toBeNull()
      submit('late-mock-code')
      await flushPromises()
      expect(post).toHaveBeenCalledOnce()
      expect(main.text.value).toBe(original)
    }
    expect(ui.modal).toBeNull()
  } finally {
    view.unmount()
    stop?.()
  }
})
