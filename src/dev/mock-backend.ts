/* Dev-only mock backend.
   Routes the generated `commands` to fake handlers with tauri-specta's `mockCommands`, so the
   real bindings run in a plain browser / vitest without Tauri. Mock data comes from the
   prototype's `lib/data.js`. Loaded only under import.meta.env.DEV when not inside Tauri. */
import { mockCommands } from '../bindings'
import type { ThreadBrief, ThreadPage, ThreadSort } from '../bindings'
import { FORUMS, THREADS } from '../lib/data.js'

const COUNT_PATTERN = /^([\d.]+)\s*(万|亿)?$/
const AGO_PATTERN = /^(\d+)\s*(分钟|小时|天)前$/

/** 把「4.2万」「1.9亿」这类展示数字还原成数值，解析不了按 0 处理。 */
function parseCount(text: unknown): number {
  if (typeof text === 'number') return text
  if (typeof text !== 'string') return 0
  const matched = text.trim().match(COUNT_PATTERN)
  const base = matched?.[1] ? Number(matched[1]) : NaN
  if (Number.isNaN(base)) return 0
  const scale = matched?.[2] === '万' ? 1e4 : matched?.[2] === '亿' ? 1e8 : 1
  return Math.round(base * scale)
}

/** 把「13小时前」「2天前」还原成距今的秒数，解析不了按 0 处理。 */
function secondsAgo(text: unknown): number {
  if (typeof text !== 'string') return 0
  const matched = text.trim().match(AGO_PATTERN)
  if (!matched?.[1]) return 0
  const unit = matched[2] === '分钟' ? 60 : matched[2] === '小时' ? 3600 : matched[2] === '天' ? 86400 : 0
  return Number(matched[1]) * unit
}

function now(): number {
  return Math.floor(Date.now() / 1000)
}

function mockGetThreads(args: { fname: string; page: number; pageSize: number; sort: ThreadSort }): ThreadPage {
  const { fname, page, pageSize, sort } = args
  const forum = FORUMS.find((f) => f.name === fname || f.displayName === fname || f.id === fname)
  // 抛普通对象（不是 Error）才会成为命令的错误值；Error 实例会被运行时原样抛出
  if (!forum) throw { kind: 'api', code: 4, message: `吧不存在: ${fname}` }
  if (page < 1 || pageSize < 1 || pageSize > 100) {
    throw { kind: 'invalid_input', code: null, message: 'page 必须从 1 起，pageSize 必须在 1..100 内' }
  }
  const stamp = now()
  const all: ThreadBrief[] = THREADS.filter((t) => t.forumId === forum.id).map((t, index): ThreadBrief => ({
    id: index + 1,
    title: t.title,
    replyNum: t.replyCount ?? 0,
    viewNum: parseCount(t.views),
    agree: t.likes ?? 0,
    isGood: Boolean(t.isGood),
    isTop: Boolean(t.isPinned),
    createTime: stamp - secondsAgo(t.time),
    lastTime: stamp - secondsAgo(t.time) + (t.replyCount ?? 0) * 60,
    authorId: 0,
    authorName: t.author ?? '',
    // 原型数据没有头像 portrait / 摘要 / 缩略图：给可直接渲染的空值
    authorPortrait: '',
    summary: t.excerpt ?? '',
    thumbnails: []
  }))
  if (sort === 'hot') all.sort((a, b) => b.replyNum - a.replyNum)
  const start = (page - 1) * pageSize
  return {
    forum: { id: FORUMS.indexOf(forum) + 1, name: forum.name },
    page: {
      currentPage: page,
      totalCount: all.length,
      totalPage: Math.max(1, Math.ceil(all.length / pageSize)),
      hasMore: start + pageSize < all.length,
      hasPrev: page > 1
    },
    threads: all.slice(start, start + pageSize)
  }
}

/** 安装假后端；重复调用会覆盖上一次的处理器。 */
export function installMockBackend(): void {
  mockCommands({ getThreads: mockGetThreads })
}
