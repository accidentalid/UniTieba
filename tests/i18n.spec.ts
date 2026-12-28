import { mount } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { uiLanguage } from '../src/lib/i18n.ts'

afterEach(() => {
  delete window.__UNITIEBA_LOCALE__
  vi.restoreAllMocks()
  vi.resetModules()
})

describe('启动语言', () => {
  it.each(['zh', 'zh-CN', 'zh-Hans-SG', 'zh_TW.UTF-8', 'ZH-Hant-HK', 'zh-MO'])('%s 使用中文', (locale) => {
    expect(uiLanguage(locale)).toBe('zh')
  })

  it.each(['en-US', 'en-CN', 'fr', 'ja-JP', 'C', 'C.UTF-8', 'POSIX', 'zho', '', undefined])(
    '%s 回退到英文',
    (locale) => {
      expect(uiLanguage(locale)).toBe('en')
    }
  )

  it.each([
    ['zh-TW', undefined, '欢迎使用 UniTieba', '同意并继续'],
    ['de-DE', undefined, 'Welcome to UniTieba', 'Agree and continue'],
    ['zh-CN', 'en', 'Welcome to UniTieba', 'Agree and continue'],
    ['en-US', 'zh', '欢迎使用 UniTieba', '同意并继续']
  ] as const)('首次使用声明跟随系统，桌面端优先于 WebView (%s, %s)', async (language, native, title, action) => {
    vi.resetModules()
    vi.spyOn(navigator, 'language', 'get').mockReturnValue(language)
    window.__UNITIEBA_LOCALE__ = native
    const { default: Bootstrap } = await import('../src/Bootstrap.vue')
    const view = mount(Bootstrap)
    expect(view.get('h1').text()).toBe(title)
    expect(view.get('.btn-primary').text()).toBe(action)
    view.unmount()
  })

  it('英文只影响界面，不替换与界面同名的帖子内容', async () => {
    window.__UNITIEBA_LOCALE__ = 'en'
    const { default: RichContent } = await import('../src/components/post/RichContent.vue')
    const { timeAgo, formatCount, forumLabel } = await import('../src/lib/format.ts')
    const { errorMessage } = await import('../src/lib/api.ts')
    const { BANG_TABS, hotTabLabel } = await import('../src/stores/explore.ts')
    const text = '首页 设置 登录 回复 English 简体中文 繁體中文'
    const view = mount(RichContent, { props: { contents: [{ type: 'text', text }] } })
    expect(view.text()).toBe(text)
    expect(BANG_TABS[0]).toEqual({ value: 'thread_uv_num', label: 'Views' })
    expect(hotTabLabel('游戏')).toBe('Gaming')
    expect(hotTabLabel('新频道')).toBe('新频道')
    expect(forumLabel('贴吧')).toBe('贴吧')
    expect(timeAgo(60, 120)).toBe('1 min ago')
    expect(formatCount(12000)).toBe('12K')
    expect(errorMessage({ kind: 'unauthorized', code: null, message: '未登录' })).toContain('log in')
    view.unmount()
  })
})
