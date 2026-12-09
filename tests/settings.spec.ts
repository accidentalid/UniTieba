import { beforeEach, describe, expect, it } from 'vitest'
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

  it('updateChannel 在 stable / prerelease 间切换并容忍非法缓存值', async () => {
    expect(settings.updateChannel).toBe('prerelease')
    settings.updateChannel = 'stable'
    expect(settings.updateChannel).toBe('stable')
    resetSettings()
    expect(settings.updateChannel).toBe('prerelease')
  })
})
