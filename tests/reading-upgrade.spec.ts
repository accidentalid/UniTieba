import { beforeEach, afterEach, it, expect, vi } from 'vitest'
import { nextTick, toRaw } from 'vue'
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { clearMocks } from '@tauri-apps/api/mocks'
import { commands, type ContentFragment } from '../src/bindings.ts'
import { installMockBackend } from '../src/dev/mock-backend.ts'
import { call } from '../src/lib/api.ts'
import { collectImages, galleryKey } from '../src/lib/gallery.ts'
import { session } from '../src/stores/session.ts'
import { activeRoute, activeTab, openThread, ws } from '../src/stores/workspace.ts'
import { recordHistory, rememberUser, history, saveReadingProgress, recordingOwner } from '../src/stores/library.ts'
import { ACCENT_PRESETS, accentForeground, resetSettings, settings } from '../src/stores/settings.ts'
import { closeOverlays, dismissTop, openCtx, openModal, ui } from '../src/stores/ui.ts'
import MediaGrid from '../src/components/post/MediaGrid.vue'
import RichContent from '../src/components/post/RichContent.vue'
import LightboxModal from '../src/components/overlays/modals/LightboxModal.vue'
import ThreadView from '../src/views/ThreadView.vue'
import ProfileView from '../src/views/ProfileView.vue'
import ReadingView from '../src/views/ReadingView.vue'

enableAutoUnmount(afterEach)
beforeEach(() => {
  localStorage.clear()
  resetSettings()
  installMockBackend()
  session.ready = true
  session.user = null
})
afterEach(() => {
  closeOverlays()
  clearMocks()
  session.user = null
  session.ready = false
  vi.restoreAllMocks()
})

const image = (url: string): ContentFragment => ({
  type: 'image',
  urlOrigin: url,
  url720: '',
  url960: url ? url + '-thumb' : '',
  originSize: 0,
  showWidth: 0,
  showHeight: 0,
  hash: ''
})
const text = (value: string): ContentFragment => ({ type: 'text', text: value })

it('图文保持顺序，只合并相邻图片，跨组打开原图和右键查看都用楼层内的下标', async () => {
  const contents = [text('甲'), image('a'), image('b'), text('乙'), image(''), image('a')]
  const frames = collectImages([
    { id: 1, floor: 3, contents: [image('a')] },
    { id: 2, floor: 5, contents }
  ])
  expect(frames.map((f) => f.url)).toEqual(['a', 'a', 'b', 'a'])
  const wrapper = mount(RichContent, {
    props: { owner: 2, contents },
    global: { provide: { [galleryKey]: () => frames } }
  })
  expect([...wrapper.element.children].map((el) => el.tagName)).toEqual(['P', 'DIV', 'P', 'DIV'])
  const last = wrapper.findAll('.mgrid-item').at(-1)!
  await last.trigger('click')
  expect(ui.modal).toMatchObject({ type: 'lightbox', images: ['a', 'b', 'a'], index: 2, gallery: { owner: 2, frames } })
  dismissTop()
  await last.trigger('contextmenu')
  expect(ui.ctx?.data).toMatchObject({ src: 'a', index: 2, gallery: { owner: 2 } })
  await wrapper.setProps({ noImage: true })
  expect(wrapper.find('img').exists()).toBe(false)
  expect(wrapper.text()).toContain('甲乙')
})

it('正文只允许超过四倍高度的长图展开和收起，原图下标不变', async () => {
  const portrait = { ...image('phone'), showWidth: 1080, showHeight: 2400 }
  const tall = { ...image('tall'), showWidth: 900, showHeight: 3600 }
  const wrapper = mount(RichContent, { props: { contents: [portrait, tall, image('strip')] } })
  expect(wrapper.findAll('.is-inline')).toHaveLength(2)
  expect(wrapper.find('.mgrid-expand').exists()).toBe(false)
  const target = wrapper.findAll('img')[2]!
  Object.defineProperties(target.element, {
    naturalWidth: { value: 900 },
    naturalHeight: { value: 4500 }
  })
  await target.trigger('load')
  expect(wrapper.findAll('.is-folded')).toHaveLength(1)
  const toggle = wrapper.get('.mgrid-expand')
  expect(toggle.attributes('aria-expanded')).toBe('false')
  await toggle.trigger('click')
  expect(wrapper.find('.is-folded').exists()).toBe(false)
  expect(toggle.attributes('aria-expanded')).toBe('true')
  expect(toggle.text()).toBe('收起长图')
  expect(target.attributes('data-preview')).toBeUndefined()
  expect(target.attributes('data-full-src')).toBe('strip')
  await toggle.trigger('click')
  expect(wrapper.findAll('.is-folded')).toHaveLength(1)
  expect(toggle.text()).toBe('展开长图')
  expect(toggle.attributes('aria-expanded')).toBe('false')
  expect(target.attributes('data-preview')).toBe('strip')
  expect(ui.modal).toBeFalsy()
  await wrapper.findAll('.mgrid-item')[2]!.trigger('click')
  expect(ui.modal).toMatchObject({ type: 'lightbox', index: 2, images: ['phone', 'tall', 'strip'] })
})

it('同一回复的多张长图可以独立收起，替换图片后按新图重新折叠', async () => {
  const dimensions = Array(2).fill({ width: 560, height: 6175 })
  const wrapper = mount(MediaGrid, { props: { images: ['a', 'b'], dimensions } })
  const [first, second] = wrapper.findAll('.mgrid-expand')
  await first!.trigger('click')
  await second!.trigger('click')
  await first!.trigger('click')
  expect(first!.attributes('aria-expanded')).toBe('false')
  expect(second!.attributes('aria-expanded')).toBe('true')
  await wrapper.setProps({ images: ['a', 'c'] })
  expect(wrapper.findAll('.is-folded')).toHaveLength(2)
})

it('正文第四张长截图仍按原比例显示，列表多图保持三张预览', () => {
  const contents = [image('a'), image('b'), image('c'), { ...image('phone'), showWidth: 560, showHeight: 1243 }]
  const post = mount(RichContent, { props: { contents } })
  expect(post.findAll('.mgrid-item')).toHaveLength(4)
  expect(post.get('.is-inline img').attributes('data-preview')).toBe('phone')
  expect(post.find('.mgrid-more').exists()).toBe(false)
  const card = mount(MediaGrid, { props: { images: ['a', 'b', 'c', 'phone'], fixedThumb: true } })
  expect(card.findAll('.mgrid-item')).toHaveLength(3)
  expect(card.get('.mgrid-more').text()).toBe('+1')
})

it('超长图按接口尺寸预留裁剪框，实际比例修正后展开，信息流仍显示长图角标', async () => {
  settings.imageGridMode = 'list'
  const wrapper = mount(RichContent, { props: { contents: [{ ...image('a'), showWidth: 300, showHeight: 1900 }] } })
  expect(wrapper.get('.mgrid-expand').text()).toContain('展开长图')
  const thumb = mount(MediaGrid, { props: { images: ['thumb'], fixedThumb: true } })
  for (const view of [wrapper, thumb]) {
    const img = view.get('img')
    Object.defineProperties(img.element, { naturalWidth: { value: 900 }, naturalHeight: { value: 1800 } })
    await img.trigger('load')
  }
  expect(wrapper.find('.mgrid-expand').exists()).toBe(false)
  expect(thumb.get('.mgrid-tag').text()).toBe('长图')
  expect(thumb.find('.is-inline').exists()).toBe(false)
})

it('长图双击切换原始尺寸与适宽，放大到 800% 后仍能切图并恢复位置', async () => {
  const wrapper = mount(LightboxModal, { props: { images: ['first', 'second'] } })
  const stage = wrapper.get('.lb-stage').element
  Object.defineProperties(stage, { clientWidth: { value: 600 }, clientHeight: { value: 440 } })
  async function load(w: number, h: number) {
    const img = wrapper.get('.lb-img')
    Object.defineProperties(img.element, {
      naturalWidth: { value: w, configurable: true },
      naturalHeight: { value: h, configurable: true }
    })
    await img.trigger('load')
    await nextTick()
  }
  const width = () => (wrapper.get('.lb-canvas').element as HTMLElement).style.width
  await load(1080, 6000)
  expect(width()).toBe('600px')
  await wrapper.get('.lb-img').trigger('dblclick')
  expect(width()).toBe('1080px')
  await wrapper.get('.lb-img').trigger('dblclick')
  expect(width()).toBe('600px')
  const zoom = wrapper.get('button[title="放大 (+)"]')
  for (let i = 0; i < 13; i++) await zoom.trigger('click')
  await nextTick()
  expect(wrapper.get('.lb-zoom-btn').text()).toBe('800%')
  stage.scrollLeft = 310
  stage.scrollTop = 670
  await wrapper.get('.next').trigger('click')
  await wrapper.get('.lb-img').trigger('error')
  expect(wrapper.get('.lb-error').text()).toContain('重新加载')
  await wrapper.get('.lb-error button').trigger('click')
  await load(1080, 640)
  await wrapper.get('button[title="旋转 (R)"]').trigger('click')
  expect((wrapper.get('.lb-canvas').element as HTMLElement).style.height).toBe('440px')
  await wrapper.get('.prev').trigger('click')
  await load(1080, 6000)
  expect(stage.scrollLeft).toBe(310)
  expect(stage.scrollTop).toBe(670)
  expect(width()).toBe('8640px')
})

it('同一原图在不同楼层不串位，切换浏览范围保持当前图', async () => {
  const frames = collectImages([
    { floor: 2, id: 10, contents: [image('b'), image('a')] },
    { floor: 4, id: 20, contents: [image('a')] }
  ])
  const wrapper = mount(LightboxModal, { props: { gallery: { owner: 20, frames } } })
  expect(wrapper.get('.count').text()).toBe('1 / 1')
  await wrapper.get('.lb-head .scope').trigger('click')
  expect(wrapper.get('.count').text()).toBe('3 / 3')
  await wrapper.get('.next').trigger('click')
  expect(wrapper.get('.lb-img').attributes('src')).toBe('b')
  await wrapper.get('.lb-head .scope').trigger('click')
  expect(wrapper.get('.count').text()).toBe('1 / 2')
})

it('Esc 逐层退出图片菜单、看图和原先的楼中楼', () => {
  openModal('subReply', { postId: 102 })
  const original = ui.modal
  openModal('lightbox', { images: ['pic'] })
  openCtx('image', new MouseEvent('contextmenu'), {})
  expect(dismissTop()).toBe(true)
  expect(ui.modal?.type).toBe('lightbox')
  dismissTop()
  expect(ui.modal).toBe(original)
  expect(ui.coveredModal).toBeNull()
  dismissTop()
  expect(dismissTop()).toBe(false)
})

it('帖子侧边返回只退回同一标签的上一页列表，不关闭新开的帖子', async () => {
  const original = ws.tabs
  ws.tabs = structuredClone(toRaw(original))
  try {
    const route = { view: 'thread' as const, threadId: 1 }
    const host = mount(ThreadView, { props: { route, pane: 'left', tabId: 'home' } })
    settings.threadOpenMode = 'current'
    openThread(1)
    await flushPromises()
    expect(host.find('.th-back-slot').exists()).toBe(true)
    for (const mode of ['tab', 'split'] as const) {
      settings.threadOpenMode = mode
      await nextTick()
      expect(host.find('.th-back-slot').exists()).toBe(false)
    }
    settings.threadOpenMode = 'current'
    await nextTick()
    await host.get('.th-back-slot button').trigger('click')
    expect(activeRoute('left')?.view).toBe('home')
    settings.threadOpenMode = 'tab'
    openThread(1)
    await host.setProps({ tabId: activeTab('left')!.id })
    settings.threadOpenMode = 'current'
    await nextTick()
    expect(host.find('.th-back-slot').exists()).toBe(false)
    openThread(2)
    await nextTick()
    expect(host.find('.th-back-slot').exists()).toBe(false)
  } finally {
    ws.tabs = original
  }
})

it('搜索按字面量高亮，Enter 循环匹配，不会重拉帖子', async () => {
  const detail = await call(commands.getPosts(1, 1, 30, 'asc', false, true, null))
  detail.posts[0]!.contents = [text('x+y. 以及 X+Y.')]
  detail.posts[1]!.contents = [text('xxxy1')]
  const get = vi.spyOn(commands, 'getPosts').mockResolvedValue({ status: 'ok', data: detail })
  const pane = document.createElement('div')
  pane.className = 'pane-scroll'
  document.body.appendChild(pane)
  const host = mount(ThreadView, {
    props: { route: { view: 'thread', threadId: 1 }, pane: ws.focused },
    attachTo: pane
  })
  await flushPromises()
  await host.get('button[title*="Ctrl + F"]').trigger('click')
  const field = host.get('.find-bar input')
  await field.setValue('x+y.')
  await nextTick()
  expect(host.findAll('mark')).toHaveLength(2)
  expect(host.get('mark.current').text()).toBe('x+y.')
  await field.trigger('keydown', { key: 'Enter' })
  expect(host.get('mark.current').text()).toBe('X+Y.')
  await field.trigger('keydown', { key: 'Enter', shiftKey: true })
  expect(host.get('mark.current').text()).toBe('x+y.')
  await field.trigger('keydown', { key: 'Escape' })
  expect(host.find('mark').exists()).toBe(false)
  expect(get).toHaveBeenCalledTimes(1)
  pane.remove()
})

it('资料请求失败时不串用本人头像与昵称，保留被访问者缓存和重试入口', async () => {
  session.user = { uid: 11, name: '本地账号', portrait: 'local-person' }
  rememberUser({ id: 44, name: '目标用户', portrait: 'other-person' })
  vi.spyOn(commands, 'getUserProfile').mockRejectedValue(new Error('断网'))
  const view = mount(ProfileView, { props: { route: { view: 'profile', userId: 44 }, pane: 'left' } })
  await flushPromises()
  expect(view.get('.pf-name').text()).toContain('目标用户')
  expect(view.get('.pf-avatar img').attributes('src')).toContain('other-person')
  expect(view.find('.pf-links').exists()).toBe(false)
  expect(view.get('.pf-stats').text()).toContain('—')
  expect(view.get('.pf-err').text()).toContain('重试')
  const unknown = mount(ProfileView, { props: { route: { view: 'profile', userId: 45 }, pane: 'left' } })
  await flushPromises()
  expect(unknown.text()).not.toContain('本地账号')
  expect(unknown.find('.pf-avatar img').exists()).toBe(false)
})
it('游客直接进入阅读历史，可按吧名过滤并显示楼层，清空需要两次确认', async () => {
  recordHistory(21, '远方', { id: 105, name: '旅行', avatar: '' })
  saveReadingProgress(21, 205, 126, recordingOwner.value)
  recordHistory(22, '今日', undefined)
  const view = mount(ReadingView, { props: { route: { view: 'reading', section: 'history' }, pane: 'left' } })
  await view.get('.list-filter input').setValue('旅行吧')
  expect(view.findAll('.reading-row')).toHaveLength(1)
  expect(view.text()).toContain('从第 126 楼继续')
  const clear = view.get('.reading-tools button')
  await clear.trigger('click')
  expect(history.value.length).toBe(2)
  await clear.trigger('click')
  expect(history.value).toEqual([])
})

it('收藏快捷入口首次显示就拉取，未登录时不发请求', async () => {
  session.user = { uid: 12, name: '浏览者', portrait: '' }
  const get = vi.spyOn(commands, 'getStoredThreads').mockResolvedValue({ status: 'ok', data: { items: [] } })
  const view = mount(ReadingView, { props: { route: { view: 'reading', section: 'favorites' }, pane: 'left' } })
  await flushPromises()
  expect(get).toHaveBeenCalledExactlyOnceWith(0, 20)
  session.user = null
  session.epoch++
  await flushPromises()
  expect(get).toHaveBeenCalledTimes(1)
  expect(view.text()).toContain('登录后查看收藏')
})

it('六组强调色在明暗两种模式下的按钮文字对比度均达到 4.5', () => {
  function lum(rgb: number[]) {
    const c = rgb.map((n) => n / 255).map((n) => (n <= 0.04045 ? n / 12.92 : ((n + 0.055) / 1.055) ** 2.4))
    return 0.2126 * c[0]! + 0.7152 * c[1]! + 0.0722 * c[2]!
  }
  for (const color of ACCENT_PRESETS) {
    for (const str of [color.rgb, color.darkRgb]) {
      const fg = accentForeground(str)
        .slice(1)
        .match(/../g)!
        .map((pair) => parseInt(pair, 16))
      const bg = str.split(',').map(Number)
      const a = lum(fg),
        b = lum(bg)
      expect((Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05)).toBeGreaterThanOrEqual(4.5)
    }
  }
})
it.each(['default', 'warm', 'gray'] as const)('阅读底色 %s 跟随窗口明暗，保留用户选择', (paper) => {
  const root = document.documentElement
  const preset = ACCENT_PRESETS[0]!
  settings.paper = paper
  for (const theme of ['light', 'dark', 'light'] as const) {
    settings.theme = theme
    expect(root.dataset.paper).toBe(paper)
    expect(root.style.getPropertyValue('--paper-accent-rgb')).toBe(theme === 'dark' ? preset.darkRgb : preset.rgb)
    expect(root.style.getPropertyValue('--paper-on-accent')).toBe(root.style.getPropertyValue('--on-accent'))
  }
})

it('深夜底色独立于浅色窗口，换回暖纸后恢复日间配色', () => {
  const root = document.documentElement
  settings.paper = 'night'
  expect(root.dataset.theme).toBe('light')
  expect(root.style.getPropertyValue('--paper-accent-rgb')).toBe(ACCENT_PRESETS[0]!.darkRgb)
  settings.paper = 'warm'
  expect(root.style.getPropertyValue('--paper-accent-rgb')).toBe(ACCENT_PRESETS[0]!.rgb)
})

it('夜间模式保留阅读底色与行距的持久化设置', async () => {
  settings.theme = 'dark'
  settings.paper = 'warm'
  settings.leading = 'loose'
  await nextTick()
  const root = document.documentElement
  expect(root.dataset.theme).toBe('dark')
  expect(root.dataset.paper).toBe('warm')
  expect(root.style.getPropertyValue('--paper-accent-rgb')).toBe(ACCENT_PRESETS[0]!.darkRgb)
  expect(JSON.parse(localStorage.getItem('unitieba.settings.v1')!)).toMatchObject({ paper: 'warm', leading: 'loose' })
  resetSettings()
  expect(root.dataset.paper).toBe('default')
  expect(root.dataset.leading).toBe('normal')
})
