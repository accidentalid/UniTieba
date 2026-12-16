import type { ContentFragment, Post } from '../bindings'
import { threadUrl } from './external'

/** 格式化用户内容时保留原文，避免正文变成 HTML、标题或嵌入资源。 */
function escapeText(value: string) {
  return value.replace(/([\\*\x60_[\]<>~|])/g, '\\$1').replace(/^(\s*)([-#+]|\d+[.])(?=\s)/gm, '$1\\$2')
}
function inline(value: string) {
  return escapeText(value.replace(/[\r\n]+/g, ' ').trim())
}
function resource(label: string, raw: string) {
  try {
    const url = new URL(raw)
    for (const key of Array.from(url.searchParams.keys())) {
      if (/^(token|access_token|auth|session|sign|signature|key|password|bduss|stoken|tbs)$/i.test(key))
        url.searchParams.delete(key)
    }
    if (['https:', 'http:'].includes(url.protocol) && !url.username && !url.password)
      return '[' + inline(label === raw ? url.href : label) + '](<' + url.href + '>)'
  } catch {
    // 不可用的地址仅显示文字。
  }
  return label === raw ? '（链接不可用）' : inline(label)
}
function fragment(item: ContentFragment) {
  switch (item.type) {
    case 'text':
    case 'at':
      return escapeText(item.text)
    case 'emoji':
      return escapeText('[' + (item.desc || item.id) + ']')
    case 'link':
      return resource(item.text || item.url, item.url)
    case 'image':
      return '\n\n' + resource('图片', item.urlOrigin || item.url960 || item.url720) + '\n\n'
    case 'video':
      return '\n\n' + resource('视频', item.src) + '\n\n'
    case 'voice':
      return '（语音）'
    default:
      return ''
  }
}

/** 只接受右键点到的一条回复，不包含首楼、其他楼层或楼中楼预览。 */
export function replyMarkdown(tid: number, title: string, post: Post): string {
  if (post.floor <= 1) return ''
  const text = (post.contents.length ? post.contents.map(fragment).join('') : escapeText(post.text)).trim()
  if (!text) return ''
  const author = inline(post.author.nickName || post.author.userName || '贴吧用户')
  const url = threadUrl(tid) + '?pid=' + post.id
  return (
    '> ' +
    text.replace(/\r?\n/g, '\n> ') +
    '\n\n' +
    author +
    ' · [' +
    (inline(title) || '贴吧原帖') +
    ' · 第 ' +
    post.floor +
    ' 楼](' +
    url +
    ')'
  )
}
