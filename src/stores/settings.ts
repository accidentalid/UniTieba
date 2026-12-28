/* ==========================================================================
   Settings store — persisted to localStorage, mirrored onto <html> data-attrs
   ========================================================================== */
import { t } from '../lib/i18n.ts'
import { reactive, watch, computed, ref } from 'vue'
import { ui } from './ui'

const KEY = 'unitieba.settings.v1'
const LEGACY_KEY = 'tieba-desktop-proto.settings.v2'

export type ThemeMode = 'light' | 'dark' | 'system'
export type AccentId = 'tieba' | 'oolong' | 'amber' | 'violet' | 'rose' | 'ink'
export type ShellStyle = 'layered' | 'flat'
export type FeedStyle = 'card' | 'divider'
export type Paper = 'default' | 'warm' | 'gray' | 'night'
export type Leading = 'tight' | 'normal' | 'loose'
export type ReadingWidth = 'compact' | 'medium' | 'wide'
export type FontSize = 'small' | 'medium' | 'large'
export type ImageGridMode = 'grid' | 'list'
export type ForumsViewMode = 'grid' | 'list'
export type ThreadOpenMode = 'current' | 'tab' | 'split'
export type UpdateChannel = 'stable' | 'prerelease'

export interface AccentPreset {
  readonly id: AccentId
  readonly name: string
  readonly rgb: string
  readonly darkRgb: string
  readonly hex: string
}

const DEFAULT_ACCENT: AccentPreset = {
  id: 'tieba',
  name: t('贴吧蓝', 'Tieba blue'),
  rgb: '70, 108, 236',
  darkRgb: '126, 156, 250',
  hex: '#466cec'
}

export const ACCENT_PRESETS: readonly AccentPreset[] = [
  DEFAULT_ACCENT,
  { id: 'oolong', name: t('乌龙青', 'Oolong teal'), rgb: '13, 148, 136', darkRgb: '80, 210, 196', hex: '#0d9488' },
  { id: 'amber', name: t('琥珀', 'Amber'), rgb: '190, 108, 10', darkRgb: '240, 164, 62', hex: '#be6c0a' },
  { id: 'violet', name: t('鸢尾紫', 'Iris'), rgb: '122, 70, 220', darkRgb: '182, 142, 248', hex: '#7a46dc' },
  { id: 'rose', name: t('绯红', 'Crimson'), rgb: '216, 56, 84', darkRgb: '248, 122, 144', hex: '#d83854' },
  { id: 'ink', name: t('墨岩', 'Slate'), rgb: '55, 58, 66', darkRgb: '214, 216, 224', hex: '#373a42' }
] as const

export interface Settings {
  theme: ThemeMode
  accentPreset: AccentId
  shell: ShellStyle
  feedStyle: FeedStyle
  paper: Paper
  leading: Leading
  readingWidth: ReadingWidth
  fontSize: FontSize
  showUserId: boolean
  defaultOpOnly: boolean
  noImageMode: boolean
  navExpanded: boolean
  rightRailCollapsed: boolean
  hoverImagePreview: boolean
  imageGridMode: ImageGridMode
  subpostNarrative: boolean
  labPosting: boolean
  showRecentForums: boolean
  recentForumsCollapsed: boolean
  forumsViewMode: ForumsViewMode
  threadOpenMode: ThreadOpenMode
  clipboardLinks: boolean
  incognito: boolean
  updateChannel: UpdateChannel
  checkUpdatesOnStartup: boolean
  blockKeywords: string[]
}

export const DEFAULT_SETTINGS: Settings = {
  theme: 'light',
  accentPreset: 'tieba',
  shell: 'layered',
  feedStyle: 'card',
  paper: 'default',
  leading: 'normal',
  readingWidth: 'medium',
  fontSize: 'medium',
  showUserId: true,
  defaultOpOnly: false,
  noImageMode: false,
  navExpanded: true, // 左侧导航栏展开（显示名称），点左上角图标或 Ctrl+B 切换
  rightRailCollapsed: false, // 收起页面右侧辅助栏
  hoverImagePreview: true,
  imageGridMode: 'grid',
  subpostNarrative: true,
  labPosting: false,
  showRecentForums: true,
  recentForumsCollapsed: false,
  forumsViewMode: 'grid',
  threadOpenMode: 'tab',
  clipboardLinks: true,
  incognito: false,
  updateChannel: 'stable',
  checkUpdatesOnStartup: true,
  blockKeywords: []
}

function defaults(): Settings {
  return { ...DEFAULT_SETTINGS, blockKeywords: [...DEFAULT_SETTINGS.blockKeywords] }
}

function oneOf<T extends string>(value: unknown, valid: readonly T[], fallback: T): T {
  return typeof value === 'string' && (valid as readonly string[]).includes(value) ? (value as T) : fallback
}

function bool(value: unknown, fallback: boolean): boolean {
  return typeof value === 'boolean' ? value : fallback
}

function keywords(value: unknown): string[] {
  if (!Array.isArray(value)) return []
  const seen = new Set<string>()
  const out: string[] = []
  for (const item of value) {
    if (typeof item !== 'string') continue
    const k = item.trim()
    if (!k || seen.has(k)) continue
    seen.add(k)
    out.push(k)
  }
  return out
}

const THEMES: readonly ThemeMode[] = ['light', 'dark', 'system']
const ACCENTS: readonly AccentId[] = ACCENT_PRESETS.map((p) => p.id)
const SHELLS: readonly ShellStyle[] = ['layered', 'flat']
const FEEDS: readonly FeedStyle[] = ['card', 'divider']
const PAPERS: readonly Paper[] = ['default', 'warm', 'gray', 'night']
const LEADINGS: readonly Leading[] = ['tight', 'normal', 'loose']
const WIDTHS: readonly ReadingWidth[] = ['compact', 'medium', 'wide']
const FONTS: readonly FontSize[] = ['small', 'medium', 'large']
const GRIDS: readonly ImageGridMode[] = ['grid', 'list']
const FORUM_VIEWS: readonly ForumsViewMode[] = ['grid', 'list']
const THREAD_OPEN_MODES: readonly ThreadOpenMode[] = ['current', 'tab', 'split']
const UPDATE_CHANNELS: readonly UpdateChannel[] = ['stable', 'prerelease']

function load(): Settings {
  const base = defaults()
  try {
    const raw = localStorage.getItem(KEY) ?? localStorage.getItem(LEGACY_KEY)
    if (!raw) return base
    const parsed: unknown = JSON.parse(raw)
    if (typeof parsed !== 'object' || parsed === null) return base
    const obj = parsed as Record<string, unknown>
    return {
      theme: oneOf(obj.theme, THEMES, base.theme),
      accentPreset: oneOf(obj.accentPreset, ACCENTS, base.accentPreset),
      shell: oneOf(obj.shell, SHELLS, base.shell),
      feedStyle: oneOf(obj.feedStyle, FEEDS, base.feedStyle),
      paper: oneOf(obj.paper, PAPERS, base.paper),
      leading: oneOf(obj.leading, LEADINGS, base.leading),
      readingWidth: oneOf(obj.readingWidth, WIDTHS, base.readingWidth),
      fontSize: oneOf(obj.fontSize, FONTS, base.fontSize),
      showUserId: bool(obj.showUserId, base.showUserId),
      defaultOpOnly: bool(obj.defaultOpOnly, base.defaultOpOnly),
      noImageMode: bool(obj.noImageMode, base.noImageMode),
      navExpanded: bool(obj.navExpanded, base.navExpanded),
      rightRailCollapsed: bool(obj.rightRailCollapsed, base.rightRailCollapsed),
      hoverImagePreview: bool(obj.hoverImagePreview, base.hoverImagePreview),
      imageGridMode: oneOf(obj.imageGridMode, GRIDS, base.imageGridMode),
      subpostNarrative: bool(obj.subpostNarrative, base.subpostNarrative),
      // 实验室功能默认关闭：不继承旧 enableReply 字段，需用户在设置 -> 实验室主动开启
      labPosting: bool(obj.labPosting, base.labPosting),
      showRecentForums: bool(obj.showRecentForums, base.showRecentForums),
      recentForumsCollapsed: bool(obj.recentForumsCollapsed, base.recentForumsCollapsed),
      forumsViewMode: oneOf(obj.forumsViewMode, FORUM_VIEWS, base.forumsViewMode),
      threadOpenMode: oneOf(
        obj.threadOpenMode,
        THREAD_OPEN_MODES,
        obj.openThreadsInNewTab === false ? 'current' : base.threadOpenMode
      ),
      clipboardLinks: bool(obj.clipboardLinks, base.clipboardLinks),
      incognito: bool(obj.incognito, base.incognito),
      updateChannel: oneOf(obj.updateChannel, UPDATE_CHANNELS, base.updateChannel),
      checkUpdatesOnStartup: bool(obj.checkUpdatesOnStartup, base.checkUpdatesOnStartup),
      blockKeywords: keywords(obj.blockKeywords)
    }
  } catch {
    return base
  }
}

export const settings = reactive<Settings>(load())

export function resetSettings(): void {
  Object.assign(settings, defaults())
}

let themeTransitioning = false

function prefersReducedMotion(): boolean {
  return typeof window !== 'undefined' && window.matchMedia('(prefers-reduced-motion: reduce)').matches
}

export function toggleTheme(origin?: { x: number; y: number }): void {
  const nextDark = !isDark()
  const nextTheme: ThemeMode = nextDark ? 'dark' : 'light'
  if (
    themeTransitioning ||
    typeof document === 'undefined' ||
    typeof document.startViewTransition !== 'function' ||
    prefersReducedMotion()
  ) {
    settings.theme = nextTheme
    return
  }

  const root = document.documentElement
  const x = origin ? Math.max(0, Math.min(window.innerWidth, origin.x)) : window.innerWidth / 2
  const y = origin ? Math.max(0, Math.min(window.innerHeight, origin.y)) : 0
  const endRadius = Math.hypot(Math.max(x, window.innerWidth - x), Math.max(y, window.innerHeight - y))
  const clipStart = `circle(0px at ${x}px ${y}px)`
  const clipEnd = `circle(${endRadius}px at ${x}px ${y}px)`

  themeTransitioning = true
  root.classList.toggle('is-theme-to-light', !nextDark)
  const transition = document.startViewTransition(() => {
    settings.theme = nextTheme
    applySettings()
  })
  void transition.ready
    .then(() => {
      root.animate(
        { clipPath: nextDark ? [clipStart, clipEnd] : [clipEnd, clipStart] },
        {
          duration: 355,
          easing: 'cubic-bezier(0.28, 0.06, 0.22, 1)',
          fill: 'forwards',
          pseudoElement: nextDark ? '::view-transition-new(root)' : '::view-transition-old(root)'
        }
      )
    })
    .catch(() => undefined)
  void transition.finished
    .finally(() => {
      root.classList.remove('is-theme-to-light')
      themeTransitioning = false
    })
    .catch(() => undefined)
}

export function toggleNav(): void {
  settings.navExpanded = !settings.navExpanded
}

/** 添加或移除一个屏蔽关键词（自动去空白；不重复添加）。 */
export function toggleBlockKeyword(kw: string): void {
  const k = kw.trim()
  if (!k) return
  const index = settings.blockKeywords.indexOf(k)
  if (index >= 0) settings.blockKeywords.splice(index, 1)
  else settings.blockKeywords.push(k)
}

/** 判断一条帖子是否命中本地屏蔽关键词（不区分大小写）。 */
export function isThreadBlocked(title: string, summary = ''): boolean {
  if (!settings.blockKeywords.length) return false
  const haystack = `${title}\n${summary}`.toLowerCase()
  return settings.blockKeywords.some((k) => haystack.includes(k.toLowerCase()))
}

/** The sidebar only expands while the window is wide enough (kept in sync with the shell). */
export const NAV_MIN_WIDTH = 1040
export const navOpen = computed(() => settings.navExpanded && ui.appWidth >= NAV_MIN_WIDTH)

watch(
  settings,
  () => {
    // Vue 已合并同一轮的变更，避免用户切换无痕或打开方式后立即关窗丢失设置。
    try {
      localStorage.setItem(KEY, JSON.stringify(settings))
    } catch {
      /* ignore */
    }
  },
  { deep: true }
)

const colorScheme = typeof window === 'undefined' ? null : window.matchMedia('(prefers-color-scheme: dark)')
const systemDark = ref(colorScheme?.matches ?? false)

function luminance(r: number, g: number, b: number): number {
  const f = (c: number): number => {
    const s = c / 255
    return s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4
  }
  return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b)
}

export function isDark(): boolean {
  return settings.theme === 'dark' || (settings.theme === 'system' && systemDark.value)
}

/** 按实际背景计算前景，悬停时让背景往远离文字的方向变化。 */
export function accentForeground(rgb: string): string {
  const [r = 0, g = 0, b = 0] = rgb.split(',').map(Number)
  const level = luminance(r, g, b)
  if (1.05 / (level + 0.05) >= 4.5) return '#ffffff'
  return (level + 0.05) / (luminance(13, 16, 22) + 0.05) >= 4.5 ? '#0d1016' : '#000000'
}
function applyAccent(root: HTMLElement, prefix: string, rgb: string) {
  const fg = accentForeground(rgb)
  root.style.setProperty(prefix + 'accent-rgb', rgb)
  root.style.setProperty(prefix + 'on-accent', fg)
  root.style.setProperty(prefix + 'accent-tint', fg === '#ffffff' ? '#000' : '#fff')
}

export function applySettings(): void {
  if (typeof document === 'undefined') return
  const root = document.documentElement
  const dark = isDark()
  root.dataset.theme = dark ? 'dark' : 'light'
  const preset = ACCENT_PRESETS.find((p) => p.id === settings.accentPreset) ?? DEFAULT_ACCENT
  applyAccent(root, '--', dark ? preset.darkRgb : preset.rgb)
  // 深夜底色始终为暗色，其余纸张跟随窗口的实际主题。
  const paperDark = dark || settings.paper === 'night'
  applyAccent(root, '--paper-', paperDark ? preset.darkRgb : preset.rgb)
  root.dataset.paper = settings.paper
  root.dataset.leading = settings.leading
  root.dataset.shell = settings.shell
  root.dataset.width = settings.readingWidth
  root.dataset.fontSize = settings.fontSize
}

watch(settings, applySettings, { deep: true, flush: 'sync' })
colorScheme?.addEventListener('change', (event) => {
  systemDark.value = event.matches
  if (settings.theme === 'system') applySettings()
})
applySettings()
