import { t } from '../lib/i18n.ts'
import type { TextPiece } from '../lib/emoticons.ts'

export type Channel = 'hot' | 'recommended' | 'following'
export interface DockState {
  docked: boolean
  edge: 'left' | 'right'
}
export type MiniRoute =
  | { kind: 'feed'; channel: Channel }
  | { kind: 'forum'; name: string }
  | { kind: 'thread'; tid: number; title?: string; postId?: number }

export interface MiniItem {
  id: number
  title: string
  text?: string
  body?: TextPiece[]
  forum: string
  author: string
  time: string
  /** 每张配图按加载优先级排列的地址。表情独立保留在正文里。 */
  images: string[][]
  replies: number
  likes: number
  floor?: number
  op?: boolean
}

export interface Cursor {
  page: number
  tag?: string
  at?: number
}
export interface MiniPage {
  title: string
  forum: string
  items: MiniItem[]
  next?: Cursor
  previous?: Cursor
  forumId?: number
}
export interface PageRequest {
  route: MiniRoute
  cursor?: Cursor
  refresh?: boolean
}
export interface Preferences {
  background: number
  opacity: number
  stealth: boolean
}
export const defaultPreferences: Preferences = { background: 96, opacity: 100, stealth: false }
export interface MiniContext {
  epoch: number
  loggedIn: boolean
  replyEnabled: boolean
  dark: boolean
  accent: string
  foreground: string
  tint: string
  prefs: Preferences
  open?: { id: number; route: MiniRoute }
}
export interface ComposerState {
  type: 'composer'
  epoch: number
  tid: number
  draft: string
  sending: boolean
  notice: string
  postId?: number
}
export type HostMessage =
  | ComposerState
  | { type: 'context'; context: MiniContext }
  | { type: 'result'; epoch: number; id: string; data?: MiniPage; error?: string }
export type ReplyRequest =
  | { type: 'select-thread'; epoch: number; tid: number }
  | { type: 'draft' | 'reply'; epoch: number; tid: number; content: string }
export type ChildMessage =
  | ReplyRequest
  | { type: 'login'; epoch: number; tid: number }
  | { type: 'ready' }
  | { type: 'load'; epoch: number; id: string; request: PageRequest }
  | { type: 'return'; epoch: number; route: MiniRoute }
  | { type: 'prefs'; epoch: number; prefs: Preferences }
  | { type: 'progress'; epoch: number; tid: number; postId: number; floor: number; seq: number }
export const TO_CHILD = 'unitieba-mini-response'
export const TO_MAIN = 'unitieba-mini-request'

export function pageTitle(route: MiniRoute): string {
  if (route.kind === 'forum') return route.name
  if (route.kind === 'thread') return route.title || t('帖子', 'Thread')
  return { hot: t('热门', 'Trending'), recommended: t('推荐', 'For You'), following: t('关注', 'Following') }[
    route.channel
  ]
}

export function sameDestination(a: MiniRoute, b: MiniRoute): boolean {
  if (a.kind === 'thread') return b.kind === 'thread' && a.tid === b.tid
  if (a.kind === 'forum') return b.kind === 'forum' && a.name === b.name
  return b.kind === 'feed' && a.channel === b.channel
}

export function mergeItems(before: MiniItem[], after: MiniItem[]): MiniItem[] {
  const seen = new Set<number>()
  return [...before, ...after].filter((item) => {
    if (seen.has(item.id)) return false
    seen.add(item.id)
    return true
  })
}
