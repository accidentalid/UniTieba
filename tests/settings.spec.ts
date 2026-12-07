import { beforeEach, describe, expect, it } from 'vitest'
import { DEFAULT_SETTINGS, resetSettings, settings, toggleNav, toggleTheme } from '../src/stores/settings.js'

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
})
