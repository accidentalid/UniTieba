import type { Comment, ContentFragment, Post } from '../bindings'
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
function body(row: Post | Comment) {
  return (row.contents.length ? row.contents.map(fragment).join('') : escapeText(row.text)).trim()
}
function author(row: Post | Comment) {
  return inline(row.author.nickName || row.author.userName || '贴吧用户')
}

export function threadMarkdown(tid: number, title: string, forum: string, posts: Post[]) {
  const url = threadUrl(tid)
  return [
    '# ' + (inline(title) || '无标题帖子'),
    '[' + inline(forum) + '吧 · 原帖](' + url + ')',
    ...posts.map(
      (post) => '## [第 ' + post.floor + ' 楼](' + url + '?pid=' + post.id + ') · ' + author(post) + '\n\n' + body(post)
    )
  ].join('\n\n')
}
export function commentsMarkdown(
  tid: number,
  pid: number,
  floor: number,
  excerpt: string,
  comments: Comment[],
  title: string
) {
  const url = threadUrl(tid) + '?pid=' + pid
  return [
    title ? '# ' + inline(title) : '',
    '## [第 ' + floor + ' 楼 · 楼中楼](' + url + ')',
    excerpt ? '> ' + escapeText(excerpt).replace(/\r?\n/g, '\n> ') : '',
    ...comments.map((row) => '**[' + author(row) + '](' + url + '&spid=' + row.id + ')**  \n' + body(row))
  ]
    .filter(Boolean)
    .join('\n\n')
}
export function quoteMarkdown(tid: number, title: string, text: string, pid?: number, floor?: number) {
  const url = threadUrl(tid) + (pid ? '?pid=' + pid : '')
  const label = (inline(title) || '贴吧原帖') + (floor ? ' · 第 ' + floor + ' 楼' : '')
  return '> ' + escapeText(text).replace(/\r?\n/g, '\n> ') + '\n\n[' + label + '](' + url + ')'
}
