import { describe, expect, it } from 'vitest'
import { DEFAULT_SETTINGS, settings, toggleNav } from '../src/stores/settings.js'

describe('settings store', () => {
  it('loads the default settings on first run (empty localStorage)', () => {
    expect(settings.theme).toBe(DEFAULT_SETTINGS.theme)
    expect(settings.readingWidth).toBe('medium')
    expect(settings.navExpanded).toBe(true)
    expect(settings.incognito).toBe(false)
  })

  it('toggleNav flips the navExpanded flag', () => {
    const before = settings.navExpanded
    toggleNav()
    expect(settings.navExpanded).toBe(!before)
    toggleNav()
    expect(settings.navExpanded).toBe(before)
  })
})
