import { beforeEach, describe, expect, it, vi } from 'vitest'
import { nextTick } from 'vue'
import {
  DEFAULT_SETTINGS,
  isThreadBlocked,
  resetSettings,
  settings,
  toggleBlockKeyword,
  toggleNav,
  toggleTheme
} from '../src/stores/settings.ts'

// settings 是模块级单例且持久化到 localStorage，先恢复初始状态避免用例间泄漏
beforeEach(() => {
  localStorage.clear()
  resetSettings()
})

describe('settings store', () => {
  it('首次运行（空 localStorage）加载全部默认设置', () => {
    expect({ ...settings }).toEqual(DEFAULT_SETTINGS)
  })

  it.each([
    [{ openThreadsInNewTab: true }, 'tab'],
    [{ openThreadsInNewTab: false }, 'current'],
    [{ threadOpenMode: 'split', openThreadsInNewTab: true }, 'split'],
    [{ threadOpenMode: 'current' }, 'current'],
    [{ theme: 'dark' }, 'tab'],
    [{ threadOpenMode: 'unknown' }, 'tab']
  ] as const)('兼容旧版打开偏好 %o 并持久化新选择', async (saved, expected) => {
    const key = 'unitieba.settings.v1'
    localStorage.setItem(key, JSON.stringify(saved))
    vi.resetModules()
    const { settings: restored } = await import('../src/stores/settings.ts')
    expect(restored.threadOpenMode).toBe(expected)
    restored.threadOpenMode = expected === 'split' ? 'tab' : 'split'
    await nextTick()
    expect(JSON.parse(localStorage.getItem(key) ?? '{}').threadOpenMode).toBe(restored.threadOpenMode)
  })

  it('首次使用与恢复默认设置均以新标签页打开帖子', () => {
    expect(settings.threadOpenMode).toBe('tab')
    settings.threadOpenMode = 'split'
    resetSettings()
    expect(settings.threadOpenMode).toBe('tab')
  })

  it('toggleNav 翻转 navExpanded', () => {
    expect(settings.navExpanded).toBe(DEFAULT_SETTINGS.navExpanded)
    toggleNav()
    expect(settings.navExpanded).toBe(!DEFAULT_SETTINGS.navExpanded)
    toggleNav()
    expect(settings.navExpanded).toBe(DEFAULT_SETTINGS.navExpanded)
  })

  it('toggleTheme 在 light / dark 间切换', () => {
    expect(settings.theme).toBe('light')
    toggleTheme()
    expect(settings.theme).toBe('dark')
    toggleTheme()
    expect(settings.theme).toBe('light')
  })

  it('屏蔽关键词添加、移除与匹配（不区分大小写，resetSettings 会清空且不污染默认值）', () => {
    expect(isThreadBlocked('普通帖子', '内容')).toBe(false)
    toggleBlockKeyword('  引流  ')
    toggleBlockKeyword('   ')
    toggleBlockKeyword('AdSense')
    expect(settings.blockKeywords).toEqual(['引流', 'AdSense'])
    expect(isThreadBlocked('这是一个引流帖')).toBe(true)
    expect(isThreadBlocked('标题正常', '正文包含 adsense 推广')).toBe(true)
    expect(isThreadBlocked('完全无关')).toBe(false)

    toggleBlockKeyword('引流')
    expect(settings.blockKeywords).toEqual(['AdSense'])
    expect(isThreadBlocked('这是一个引流帖')).toBe(false)

    resetSettings()
    expect(settings.blockKeywords).toEqual([])
    expect(DEFAULT_SETTINGS.blockKeywords).toEqual([])
  })

  it('新安装与重置设置时默认只接收正式版更新', () => {
    expect(settings.updateChannel).toBe('stable')
    expect(settings.checkUpdatesOnStartup).toBe(true)
    settings.updateChannel = 'prerelease'
    settings.checkUpdatesOnStartup = false
    resetSettings()
    expect(settings.updateChannel).toBe('stable')
    expect(settings.checkUpdatesOnStartup).toBe(true)
  })

  it.each([
    ['stable', 'stable'],
    ['prerelease', 'prerelease'],
    ['invalid', 'stable']
  ])('覆盖升级保留有效的更新通道 %s', async (saved, expected) => {
    localStorage.setItem('unitieba.settings.v1', JSON.stringify({ updateChannel: saved }))
    vi.resetModules()
    const { settings: restored } = await import('../src/stores/settings.ts')
    expect(restored.updateChannel).toBe(expected)
    expect(restored.checkUpdatesOnStartup).toBe(true)
  })

  it('关闭启动检查后，下次启动保留选择', async () => {
    settings.checkUpdatesOnStartup = false
    await nextTick()
    vi.resetModules()
    const { settings: restored } = await import('../src/stores/settings.ts')
    expect(restored.checkUpdatesOnStartup).toBe(false)
  })
})
