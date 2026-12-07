/* ==========================================================================
   Settings store — persisted to localStorage, mirrored onto <html> data-attrs
   ========================================================================== */
import { reactive, watch, computed } from 'vue'
import { ACCENT_PRESETS } from '../lib/data.js'
import { ui } from './ui'

const KEY = 'tieba-desktop-proto.settings.v2'

export const DEFAULT_SETTINGS = {
  theme: 'light', // light | dark | system
  accentPreset: 'tieba',
  shell: 'layered', // layered | flat
  feedStyle: 'card', // card | divider
  readingWidth: 'medium', // compact | medium | wide
  fontSize: 'medium', // small | medium | large
  showUserId: true,
  defaultOpOnly: false,
  noImageMode: false,
  showNavCollections: true,
  navExpanded: true, // 左侧导航栏展开（显示名称），点左上角图标或 Ctrl+B 切换
  rightRailCollapsed: false, // 收起页面右侧辅助栏
  hoverImagePreview: true,
  imageGridMode: 'grid', // grid | list
  subpostNarrative: true,
  enableReply: true,
  showRecentForums: true,
  recentForumsCollapsed: false,
  forumsViewMode: 'grid', // grid | list
  openThreadsInNewTab: false,
  incognito: false,
  dnd: false
}

function load() {
  try {
    const raw = localStorage.getItem(KEY)
    if (!raw) return { ...DEFAULT_SETTINGS }
    return { ...DEFAULT_SETTINGS, ...JSON.parse(raw) }
  } catch {
    return { ...DEFAULT_SETTINGS }
  }
}

export const settings = reactive(load())

export function resetSettings() {
  Object.assign(settings, DEFAULT_SETTINGS)
}

export function toggleTheme() {
  settings.theme = settings.theme === 'dark' ? 'light' : 'dark'
}

export function toggleNav() {
  settings.navExpanded = !settings.navExpanded
}

/** The sidebar only expands while the window is wide enough (kept in sync with the shell). */
export const NAV_MIN_WIDTH = 1040
export const navOpen = computed(() => settings.navExpanded && ui.appWidth >= NAV_MIN_WIDTH)

let saveTimer = null
watch(
  settings,
  () => {
    clearTimeout(saveTimer)
    saveTimer = setTimeout(() => {
      try {
        localStorage.setItem(KEY, JSON.stringify(settings))
      } catch {
        /* ignore */
      }
    }, 120)
  },
  { deep: true }
)

const systemDark = () => typeof window !== 'undefined' && window.matchMedia('(prefers-color-scheme: dark)').matches

function luminance(r, g, b) {
  const f = (c) => {
    c /= 255
    return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4
  }
  return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b)
}

export function isDark() {
  return settings.theme === 'dark' || (settings.theme === 'system' && systemDark())
}

export function applySettings() {
  if (typeof document === 'undefined') return
  const root = document.documentElement
  const dark = isDark()
  root.dataset.theme = dark ? 'dark' : 'light'
  const preset = ACCENT_PRESETS.find((p) => p.id === settings.accentPreset) || ACCENT_PRESETS[0]
  const rgb = dark ? preset.darkRgb : preset.rgb
  root.style.setProperty('--accent-rgb', rgb)
  const [r, g, b] = rgb.split(',').map(Number)
  root.style.setProperty('--on-accent', luminance(r, g, b) > 0.42 ? '#0d1016' : '#ffffff')
  root.dataset.shell = settings.shell
  root.dataset.width = settings.readingWidth
  root.dataset.fontSize = settings.fontSize
}

watch(settings, applySettings, { deep: true, flush: 'sync' })
if (typeof window !== 'undefined') {
  window.matchMedia('(prefers-color-scheme: dark)').addEventListener('change', () => {
    if (settings.theme === 'system') applySettings()
  })
}
applySettings()
