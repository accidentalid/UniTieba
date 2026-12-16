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
  | { view: 'thread'; threadId: number; page?: number; postId?: number; commentId?: number }
  | { view: 'bar'; forumName: string }

// 与 commands/clipboard.rs 的原生筛选保持一致。只从明确支持的贴吧地址取路由参数。
const tiebaHosts = new Set([
  'tieba.baidu.com',
  'www.tieba.baidu.com',
  'm.tieba.baidu.com',
  'c.tieba.baidu.com',
  'static.tieba.baidu.com',
  'tieba.baidu.cn',
  'tieba.com'
])
function positiveId(value: string | null | undefined): number | undefined {
  if (!value || !/^\d+$/.test(value)) return
  const id = Number(value)
  return Number.isSafeInteger(id) && id > 0 ? id : undefined
}

export function tiebaLinkRoute(rawUrl: string): TiebaLink | null {
  const url = parseExternal(rawUrl)
  if (
    !url ||
    !['https:', 'http:'].includes(url.protocol) ||
    !tiebaHosts.has(url.hostname) ||
    url.username ||
    url.password ||
    url.port
  )
    return null
  const path = url.pathname.replace(/\/+$/, '')
  const thread = /^\/p\/(\d+)$/.exec(path)
  if (!thread && !['/f', '/mo/q', '/mo/q/m', '/mo/q/m/post'].includes(path)) return null
  const params = url.searchParams
  const threadId = positiveId(thread ? thread[1] : (params.get('kz') ?? params.get('tid')))
  if (threadId) {
    const page = positiveId(params.get('pn'))
    const commentId = positiveId(params.get('spid')) ?? positiveId(params.get('cid'))
    const postId = positiveId(params.get('pid')) ?? positiveId(url.hash.slice(1))
    return {
      view: 'thread',
      threadId,
      ...(page && page >= 2 && page <= 2147483647 ? { page } : {}),
      ...(commentId ? { commentId } : postId ? { postId } : {})
    }
  }
  const forumName = (params.get('kw') ?? params.get('word'))?.trim()
  return !thread && forumName && forumName.length <= 100 && !forumName.includes('\uFFFD')
    ? { view: 'bar', forumName }
    : null
}

/** 分享文本可以在网址前后夹带帖子名、括号和标点。 */
export function tiebaLinkFromText(text: string): TiebaLink | null {
  if (text.length > 8192) return null
  for (const [url] of text.matchAll(/https?:\/\/[^\s】），。！？、”》」>"]+/gi)) {
    const link = tiebaLinkRoute(url.replace(/[)\],.!]+$/, ''))
    if (link) return link
  }
  return null
}
