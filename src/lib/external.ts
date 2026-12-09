/* 外链处理：贴吧站内的帖子 / 吧地址在应用内打开，其余交给系统浏览器。 */
import { isTauri } from '@tauri-apps/api/core'
import { openUrl } from '@tauri-apps/plugin-opener'
import { call } from './api'
import { commands } from '../bindings'

/** 允许交给系统浏览器的协议；其余（javascript:、file:、自定义协议等）一律不打开。 */
const BROWSER_PROTOCOLS = ['http:', 'https:', 'mailto:']

/** 解析并校验一个外链；协议不在白名单里（或根本不是合法地址）时返回 null。 */
function parseExternal(rawUrl: string): URL | null {
  try {
    const url = new URL(rawUrl)
    return BROWSER_PROTOCOLS.includes(url.protocol) ? url : null
  } catch {
    return null
  }
}

/** 在应用外打开一个链接（系统默认浏览器）。不合法的地址静默忽略。 */
export function openExternal(rawUrl: string): void {
  const url = parseExternal(rawUrl)
  if (!url) return
  if (isTauri()) {
    // 权限被拒、系统没有默认浏览器等情况：没有可做的事，不上报
    void openUrl(url.href).catch(() => undefined)
    return
  }
  window.open(url.href, '_blank', 'noopener,noreferrer')
}

/** 复制文本到剪贴板；返回是否成功（剪贴板权限被拒等情况会失败）。 */
export async function copyText(text: string): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(text)
    return true
  } catch {
    return false
  }
}

/** 通过 Rust 后端下载网络图片并写入系统剪贴板。 */
export async function copyImage(url: string): Promise<void> {
  await call(commands.copyImage(url))
}

/** 帖子的网页地址（分享 / 复制链接用）。 */
export function threadUrl(tid: number): string {
  return `https://tieba.baidu.com/p/${tid}`
}

export type TiebaLink =
  { view: 'thread'; threadId: number; page?: number; postId?: number } | { view: 'bar'; forumName: string }

const THREAD_LINK = /tieba\.baidu\.com\/p\/(\d+)(\?[^#]*)?/i
const FORUM_LINK = /tieba\.baidu\.com\/f\?(?:[^#]*&)?kw=([^&#]+)/i

/** 贴吧站内链接 → 应用内路由；不是站内链接返回 null。 */
export function tiebaLinkRoute(rawUrl: string): TiebaLink | null {
  const thread = rawUrl.match(THREAD_LINK)
  if (thread?.[1]) {
    const params = new URLSearchParams(thread[2] ?? '')
    const page = Number(params.get('pn'))
    const postId = Number(params.get('pid'))
    return {
      view: 'thread',
      threadId: Number(thread[1]),
      ...(page >= 2 ? { page } : {}),
      ...(postId >= 1 ? { postId } : {})
    }
  }
  const forum = rawUrl.match(FORUM_LINK)
  if (forum?.[1]) return { view: 'bar', forumName: decodeURIComponent(forum[1].replace(/\+/g, ' ')) }
  return null
}
