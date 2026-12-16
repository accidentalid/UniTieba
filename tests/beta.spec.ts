import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import { flushPromises, mount, enableAutoUnmount } from '@vue/test-utils'
import { nextTick } from 'vue'
import { clearMocks } from '@tauri-apps/api/mocks'
import Bootstrap from '../src/Bootstrap.vue'
import HomeView from '../src/views/HomeView.vue'
import ReadingView from '../src/views/ReadingView.vue'
import SearchPopover from '../src/components/overlays/SearchPopover.vue'
import { commands } from '../src/bindings.ts'
import { installMockBackend } from '../src/dev/mock-backend.ts'
import { call } from '../src/lib/api.ts'
import { tiebaLinkFromText, tiebaLinkRoute } from '../src/lib/external.ts'
import { quoteMarkdown, threadMarkdown, commentsMarkdown } from '../src/lib/markdown.ts'
import { usePaged } from '../src/composables/usePaged.ts'
import { session } from '../src/stores/session.ts'
import { resetSettings, settings } from '../src/stores/settings.ts'
import { recordHistory, recordingOwner, saveReadingProgress, searchHistory } from '../src/stores/library.ts'
import { closeOverlays, focusSearch, ui } from '../src/stores/ui.ts'
import { activeRoute } from '../src/stores/workspace.ts'

const url = 'https://tieba.baidu.com/p/1?pn=3&pid=102'
const readText = vi.fn<() => Promise<string>>()
const priorClipboard = Object.getOwnPropertyDescriptor(navigator, 'clipboard')
enableAutoUnmount(afterEach)
beforeEach(() => {
  localStorage.clear()
  resetSettings()
  installMockBackend()
  session.ready = false
  session.user = null
  readText.mockReset().mockResolvedValue('分享 ' + url)
  Object.defineProperty(navigator, 'clipboard', { configurable: true, value: { readText } })
})
afterEach(() => {
  if (priorClipboard) Object.defineProperty(navigator, 'clipboard', priorClipboard)
  else Reflect.deleteProperty(navigator, 'clipboard')
  closeOverlays()
  vi.restoreAllMocks()
  clearMocks()
})

it('未同意前不校验账号或读剪贴板，拒绝后不留同意标志', async () => {
  const user = vi.spyOn(commands, 'getCurrentUser')
  const app = mount(Bootstrap, { global: { stubs: { App: true } } })
  await flushPromises()
  expect(app.text()).toContain('独立开发')
  expect(user).not.toHaveBeenCalled()
  await app.get('.modal-foot button').trigger('click')
  expect(app.text()).toContain('已退出')
  expect(localStorage.getItem('unitieba.notice.accepted')).toBeNull()
  expect(readText).not.toHaveBeenCalled()
})
it('首次同意才引导登录，可关闭自动识别，恢复界面默认项不重弹声明', async () => {
  const options = { global: { stubs: { App: true } } }
  const app = mount(Bootstrap, options)
  await app.get('input').setValue(false)
  await app.get('.btn-primary').trigger('click')
  await flushPromises()
  expect(ui.modal).toMatchObject({ type: 'login', welcome: true })
  expect(settings.clipboardLinks).toBe(false)
  expect(session.ready).toBe(true)
  closeOverlays()
  resetSettings()
  const second = mount(Bootstrap, options)
  await flushPromises()
  expect(second.find('#notice-title').exists()).toBe(false)
  expect(ui.modal).toBeNull()
  expect(readText).not.toHaveBeenCalled()
})
it('首页默认游客看热门、登录看推荐，保留手选频道', async () => {
  session.ready = true
  const home = mount(HomeView, { props: { route: { view: 'home' } } })
  const selected = () => home.get('.home-head .seg [aria-selected="true"]').text()
  await flushPromises()
  expect(selected()).toBe('热门')
  session.user = { uid: 123, name: '示例用户', portrait: '' }
  session.epoch++
  await flushPromises()
  expect(selected()).toBe('推荐')
  await home.setProps({ route: { view: 'home', channel: 'hot' } })
  expect(selected()).toBe('热门')
})
it('识别贴吧的帖子、吧和楼中楼地址，拒绝混淆域名和越界编号', () => {
  expect(tiebaLinkFromText('分享【' + url + '】')).toEqual({ view: 'thread', threadId: 1, postId: 102, page: 3 })
  expect(tiebaLinkFromText(url + '&spid=500')).toEqual({ view: 'thread', threadId: 1, commentId: 500, page: 3 })
  expect(tiebaLinkFromText('https://tieba.baidu.com/p/32#124')).toMatchObject({ threadId: 32, postId: 124 })
  expect(tiebaLinkFromText('https://tieba.baidu.com/f?kw=%E6%B5%8B%E8%AF%95')).toEqual({
    view: 'bar',
    forumName: '测试'
  })
  expect(tiebaLinkRoute('https://tieba.baidu.com/mo/q/m?kz=45&pid=8')).toMatchObject({ threadId: 45, postId: 8 })
  for (const text of [
    'https://tieba.baidu.com.invalid/p/1',
    'https://u@tieba.baidu.com/p/12',
    'file://tieba.baidu.com/p/2',
    'https://tieba.baidu.com/p/9007199254740993',
    'https://tieba.baidu.com/p/2abc',
    'https://tieba.baidu.com/f?kw=%E6'
  ]) {
    expect(tiebaLinkFromText(text)).toBeNull()
  }
})
it('每次打开搜索只读一次，取消后不回填、不发联想、不存搜索历史', async () => {
  session.ready = true
  const suggest = vi.spyOn(commands, 'searchSuggest')
  focusSearch()
  const panel = mount(SearchPopover)
  await flushPromises()
  expect(panel.get('.direct').text()).toContain('第 2 楼')
  expect(panel.get('input').element.value).toBe('')
  focusSearch()
  await panel.get('.direct .btn').trigger('click')
  expect(panel.find('.direct').exists()).toBe(false)
  expect(readText).toHaveBeenCalledTimes(1)
  expect(searchHistory.value).toEqual([])
  expect(suggest).not.toHaveBeenCalled()
})
it('关闭自动识别后手动粘贴可回车直达，明确的 pid 优先于页码', async () => {
  session.ready = true
  settings.clipboardLinks = false
  settings.threadOpenMode = 'current'
  focusSearch()
  const panel = mount(SearchPopover)
  await panel.get('input').setValue(url)
  await flushPromises()
  expect(panel.get('.direct').text()).toContain('已粘贴')
  await panel.get('input').trigger('keydown', { key: 'Enter' })
  expect(ui.popover).toBeNull()
  expect(activeRoute('left')).toMatchObject({ threadId: 1, postId: 102 })
  expect(searchHistory.value).toEqual([])
  expect(readText).not.toHaveBeenCalled()
})
it('忽略非贴吧剪贴板，异步结果不能覆盖已经输入的关键词', async () => {
  const fetch = vi.spyOn(commands, 'getPosts')
  readText.mockResolvedValueOnce('这是其他文字')
  const panel = mount(SearchPopover)
  await flushPromises()
  expect(panel.text()).not.toContain('其他文字')
  let resolve!: (text: string) => void
  readText.mockReturnValueOnce(
    new Promise<string>((done) => {
      resolve = done
    })
  )
  const late = mount(SearchPopover)
  await late.get('input').setValue('手动搜索')
  resolve(url)
  await flushPromises()
  expect(late.find('.direct').exists()).toBe(false)
  expect(fetch).not.toHaveBeenCalled()
})
it('阅读中心对游客提供本机进度，收藏需要登录', async () => {
  session.ready = true
  recordHistory(1, '测试帖', undefined)
  saveReadingProgress(1, 102, 2, recordingOwner.value)
  const center = mount(ReadingView, { props: { route: { view: 'reading' }, pane: 'left' } })
  expect(center.text()).toContain('第 2 楼')
  const stored = vi.spyOn(commands, 'getStoredThreads')
  await center.findAll('.seg-btn')[2]!.trigger('click')
  await nextTick()
  expect(center.text()).toContain('登录后查看收藏')
  expect(stored).not.toHaveBeenCalled()
})
it('空页暂停自动加载，可重试原页或跳到下一页，重复游标不死循环', async () => {
  const fetch = vi.fn(async (page: number) => (page === 2 ? [] : [page]))
  const list = usePaged<number[], number, number>({
    manualOnEmpty: true,
    head: () => 1,
    fetch,
    items: (items) => items,
    key: (id) => id,
    next: (_, page) => Math.min(page + 1, 3)
  })
  await list.reload()
  await list.loadMore()
  expect(list.paused.value).toBe(true)
  await list.retryEmpty()
  expect(fetch).toHaveBeenLastCalledWith(2)
  await list.loadMore()
  expect(list.items.value).toEqual([1, 3])
  expect(list.paused.value).toBe(false)
  await list.loadMore()
  expect(list.hasMore.value).toBe(false)
})
it('Markdown 标注实际楼层和原帖链接，引用不执行 HTML，附带楼中楼链接', async () => {
  const detail = await call(commands.getPosts(1, 1, 30, 'asc', false, false, null))
  const post = detail.posts[1]!
  const md = threadMarkdown(1, '主题', '测试', [post])
  expect(md).toContain('第 2 楼](https://tieba.baidu.com/p/1?pid=102)')
  expect(md).not.toContain('第 1 楼')
  expect(quoteMarkdown(1, '主题', '<img>\n第二行', 102, 2)).toContain('> \\<img\\>\n> 第二行')
  expect(commentsMarkdown(1, 102, 2, '摘要', [{ ...post, id: 888, replyToUserId: 0 }], '主题')).toContain(
    '?pid=102&spid=888'
  )
})
