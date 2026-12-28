import { commands, type ContentFragment, type FeedThread, type Post } from '../bindings.ts'
import { call } from '../lib/api.ts'
import { emoticonUrl, registerEmoticon, splitTextEmoticons, type TextPiece } from '../lib/emoticons.ts'
import { picture } from '../lib/gallery.ts'
import { cardFromBrief } from '../lib/models.ts'
import { timeAgo } from '../lib/format.ts'
import { isThreadBlocked } from '../stores/settings.ts'
import { pageTitle, type MiniItem, type MiniPage, type PageRequest } from './model.ts'

const PAGE_SIZE = 30

function imageSources(...urls: (string | undefined)[]) {
  return [...new Set(urls.filter((url): url is string => !!url))]
}

function pictures(parts: ContentFragment[]) {
  const result: string[][] = []
  for (const part of parts) {
    if (part.type !== 'image') continue
    const { thumb, url } = picture(part)
    const sources = imageSources(part.url720, thumb, url)
    if (sources.length) result.push(sources)
  }
  return result
}

function feedItems(cards: FeedThread[]): MiniItem[] {
  return cards
    .filter((card) => !isThreadBlocked(card.title, card.summary))
    .map((card) => ({
      id: card.id,
      title: card.title,
      text: card.summary,
      author: card.author.name,
      forum: card.forum.name,
      time: timeAgo(card.lastReplyTime),
      images: Array.from({ length: Math.max(card.thumbnails.length, card.originThumbnails.length) }, (_, index) =>
        imageSources(card.thumbnails[index], card.originThumbnails[index])
      ).filter((urls) => urls.length),
      replies: card.replyNum,
      likes: card.agreeNum
    }))
}
function floorBody(post: Post): TextPiece[] {
  const body: TextPiece[] = []
  for (const part of post.contents) {
    if (part.type === 'emoji') {
      registerEmoticon(part.id, part.desc)
      const url = emoticonUrl(part.id, part.desc)
      const desc = part.desc || part.id
      if (url) body.push({ type: 'emoji', id: part.id, desc, url })
      else if (desc) body.push({ type: 'text', text: '[' + desc + ']' })
    } else if (part.type === 'text' && part.text) {
      body.push(...splitTextEmoticons(part.text))
    } else if (part.type === 'at') {
      body.push({ type: 'text', text: part.text })
    } else if (part.type === 'link') {
      body.push({ type: 'text', text: part.text || part.title || part.url })
    }
  }
  return !body.length && post.text ? splitTextEmoticons(post.text) : body
}

function floorItem(post: Post, forum: string, firstPostContent?: ContentFragment[]): MiniItem {
  const images = pictures(post.contents)
  return {
    id: post.id,
    floor: post.floor,
    op: post.isThreadAuthor,
    author: post.author.nickName || post.author.userName,
    forum,
    title: '',
    body: floorBody(post),
    images: !images.length && firstPostContent ? pictures(firstPostContent) : images,
    time: timeAgo(post.createTime),
    likes: post.agree,
    replies: post.replyNum
  }
}

// 正式环境只有主窗口调用数据层，子窗只接收渲染所需的字段。
export async function fetchMiniPage({ route, cursor, refresh = false }: PageRequest): Promise<MiniPage> {
  const page = cursor?.page ?? 1
  const title = pageTitle(route)
  if (route.kind === 'thread') {
    // 锚点请求返回从目标楼层开始的窗口。只取页码，再按正常分页读取完整一页。
    let target = page
    if (!cursor && route.postId) {
      const hit = await call(commands.getPosts(route.tid, 1, PAGE_SIZE, 'asc', false, false, route.postId))
      target = Math.min(hit.page.currentPage || 1, hit.page.totalPage || Infinity)
    }
    const detail = await call(commands.getPosts(route.tid, target, PAGE_SIZE, 'asc', false, false, null))
    const current = Math.min(detail.page.currentPage || target, detail.page.totalPage || Infinity)
    return {
      title: detail.thread.title || title,
      forum: detail.forum.name,
      forumId: detail.forum.id,
      items: detail.posts.map((post) =>
        floorItem(post, detail.forum.name, post.id === detail.thread.firstPostId ? detail.thread.contents : undefined)
      ),
      next: detail.page.hasMore ? { page: current + 1 } : undefined,
      previous: current > 1 ? { page: current - 1 } : undefined
    }
  }
  if (route.kind === 'forum') {
    const result = await call(commands.getThreads(route.name, page, PAGE_SIZE, 'reply', false))
    return {
      title: result.forum.name || route.name,
      forum: result.forum.name,
      forumId: result.forum.id,
      items: feedItems(result.threads.map((item) => cardFromBrief(item, { ...result.forum, avatar: '' }))),
      next: result.page.hasMore ? { page: page + 1 } : undefined
    }
  }
  if (route.channel === 'hot') {
    const result = await call(commands.getHotThreads(null))
    return { title, forum: '', items: feedItems(result.items) }
  }
  if (route.channel === 'following') {
    const result = await call(commands.getUserlike(cursor?.tag ?? '', cursor?.at ?? 0))
    return {
      title,
      forum: '',
      items: feedItems(result.items.map((row) => row.thread)),
      next: result.page.hasMore ? { page: page + 1, tag: result.page.pageTag, at: result.page.requestUnix } : undefined
    }
  }
  const result = await call(commands.getPersonalized(page, refresh))
  return {
    title,
    forum: '',
    items: feedItems(result.items),
    next: result.page.hasMore ? { page: page + 1 } : undefined
  }
}
