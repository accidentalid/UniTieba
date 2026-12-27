/* Dev-only mock backend.
   Routes the generated `commands` to fake handlers with tauri-specta's `mockCommands`, so the
   real bindings run in a plain browser / vitest without Tauri. Mock data comes from the
   prototype's `lib/data.js`. Loaded only under import.meta.env.DEV when not inside Tauri. */
import { mockCommands } from '../bindings'
import type {
  BangForum,
  FeedPage,
  FeedThread,
  FollowedForumsPage,
  ForumDetail,
  ForumSearchResult,
  HotFeedPage,
  Post,
  PostsPageInfo,
  SearchPage,
  SearchSort,
  ThreadBrief,
  ThreadDetail,
  ThreadPage,
  ThreadSearchItem,
  ThreadSort,
  ThreadTab,
  TopicItem,
  UpdateChannel,
  UpdateCheckResult,
  AppAboutMeta,
  UserContentPage,
  UserHome,
  UserLikePage,
  UserSearchResult
} from '../bindings'
import { FORUMS, HOT_TOPICS, THREADS } from '../lib/data.js'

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

function findForum(fname?: string | null, fid?: number | null) {
  if (fid && fid > 0 && FORUMS[fid - 1]) return FORUMS[fid - 1]!
  if (fname) return FORUMS.find((f) => f.name === fname || f.displayName === fname || f.id === fname)
  return undefined
}

function toFeedThread(t: (typeof THREADS)[number], index: number, stamp: number): FeedThread {
  const forumIdx = FORUMS.findIndex((f) => f.id === t.forumId)
  const forum = forumIdx >= 0 ? FORUMS[forumIdx] : FORUMS[0]
  return {
    id: index + 1,
    title: t.title,
    summary: t.excerpt ?? t.floors[0]?.text ?? '',
    thumbnails: ((t.images ?? []) as unknown[]).filter(
      (src): src is string => typeof src === 'string' && src.length > 0
    ),
    originThumbnails: ((t.images ?? []) as unknown[]).filter(
      (src): src is string => typeof src === 'string' && src.length > 0
    ),
    forum: {
      id: forumIdx >= 0 ? forumIdx + 1 : 1,
      name: forum?.name ?? t.forumId,
      avatar: forum?.avatar ?? ''
    },
    author: {
      id: index + 100,
      name: t.author ?? '贴吧网友',
      avatar: typeof t.authorAvatar === 'string' ? t.authorAvatar : ''
    },
    replyNum: t.replyCount ?? 0,
    viewNum: parseCount(t.views),
    agreeNum: t.likes ?? 0,
    lastReplyTime: stamp - secondsAgo(t.time),
    isTop: Boolean(t.isPinned),
    isGood: Boolean(t.isGood)
  }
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
    thumbnails: [],
    originThumbnails: []
  }))
  if (sort === 'hot') all.sort((a, b) => b.replyNum - a.replyNum)
  else if (sort === 'create') all.sort((a, b) => b.createTime - a.createTime)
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

function mockGetForumDetail(args: { fname: string | null; fid: number | null }): ForumDetail {
  const forum = findForum(args.fname, args.fid) ?? FORUMS[0]!
  const fid = Math.max(1, FORUMS.indexOf(forum) + 1)
  return {
    fid,
    fname: forum.name,
    category: '社区兴趣',
    avatar: forum.avatar,
    originAvatar: forum.avatar,
    slogan: forum.slogan ?? '',
    memberNum: parseCount(forum.members),
    postNum: parseCount(forum.postTotal),
    hasBawu: true
  }
}

function mockGetForumTabs(): ThreadTab[] {
  return [
    { tabId: 101, tabName: '讨论交流' },
    { tabId: 102, tabName: '交易求助' }
  ]
}

function mockGetPosts(args: { tid: number; page: number; pageSize: number }): ThreadDetail {
  const stamp = now()
  const idx = Math.max(0, Math.min(THREADS.length - 1, (args.tid || 1) - 1))
  const t = THREADS[idx]!
  const forumIdx = FORUMS.findIndex((f) => f.id === t.forumId)
  const forum = forumIdx >= 0 ? FORUMS[forumIdx]! : FORUMS[0]!
  const fid = forumIdx >= 0 ? forumIdx + 1 : 1
  const authorAvatar = typeof t.authorAvatar === 'string' ? t.authorAvatar : ''
  const floors = Array.isArray(t.floors) ? t.floors : []

  const posts: Post[] = floors.map((f, i): Post => ({
    id: (args.tid || 1) * 100 + i + 1,
    floor: f.floor ?? i + 1,
    author: {
      userId: 1000 + i,
      portrait: typeof f.avatar === 'string' ? f.avatar : '',
      userName: String(f.author ?? '贴吧网友'),
      nickName: String(f.author ?? '贴吧网友'),
      level: Number(f.level ?? 5),
      gender: 0,
      ipAddress: String(f.ip ?? ''),
      icons: [],
      isBawu: false,
      isVip: false
    },
    authorId: 1000 + i,
    contents: [{ type: 'text', text: String(f.text ?? '') }],
    text: String(f.text ?? ''),
    sign: '',
    agree: Number(f.likes ?? 0),
    hasAgree: false,
    disagree: 0,
    replyNum: 0,
    createTime: stamp - secondsAgo(f.time),
    isThreadAuthor: Boolean(f.isOp),
    comments: []
  }))

  const page: PostsPageInfo = {
    pageSize: args.pageSize,
    currentPage: args.page,
    totalPage: 1,
    hasMore: false,
    hasPrev: false
  }

  return {
    thread: {
      id: args.tid || 1,
      title: t.title,
      author: {
        userId: 999,
        portrait: authorAvatar,
        userName: t.author ?? '楼主',
        nickName: t.author ?? '楼主',
        level: t.authorLevel ?? 10,
        gender: 0,
        ipAddress: t.ip ?? '',
        icons: [],
        isBawu: false,
        isVip: false
      },
      authorId: 999,
      // 首楼 pid = 第一层楼层的 id（真实数据里两者一致，帖子页靠它认出主楼）
      firstPostId: (args.tid || 1) * 100 + 1,
      createTime: stamp - secondsAgo(t.time),
      viewNum: parseCount(t.views),
      replyNum: t.replyCount ?? posts.length,
      shareNum: 0,
      agree: t.likes ?? 0,
      disagree: 0,
      collectNum: 0,
      isShare: false,
      isGood: Boolean(t.isGood),
      isTop: Boolean(t.isPinned),
      isFavorited: false,
      contents: [{ type: 'text', text: String(floors[0]?.text ?? t.excerpt ?? '') }]
    },
    forum: {
      id: fid,
      name: forum.name,
      category: '社区兴趣',
      subcategory: '',
      memberNum: parseCount(forum.members),
      postNum: parseCount(forum.postTotal)
    },
    page,
    posts
  }
}

function mockGetPersonalized(): FeedPage {
  const stamp = now()
  return {
    page: { hasMore: false, pageTag: '', requestUnix: 0 },
    items: THREADS.slice(0, 8).map((t, i) => toFeedThread(t, i, stamp))
  }
}

function mockGetHotThreads(): HotFeedPage {
  const stamp = now()
  return {
    page: { hasMore: false, pageTag: '', requestUnix: 0 },
    items: THREADS.slice(0, 8).map((t, i) => toFeedThread(t, i, stamp)),
    tabs: [
      { code: 'all', name: '全部' },
      { code: 'game', name: '游戏' },
      { code: 'tech', name: '数码' }
    ]
  }
}

function mockGetUserlike(): UserLikePage {
  return { page: { hasMore: false, pageTag: '', requestUnix: 0 }, items: [] }
}

function mockGetTopicList(): TopicItem[] {
  return HOT_TOPICS.slice(0, 8).map((t, i) => ({
    topicId: i + 1,
    topicName: t.title,
    discussNum: parseCount(t.heat),
    tag: t.badgeType === 'new' ? 1 : 2,
    topicDesc: '',
    topicPic: ''
  }))
}

function mockGetForumBang(): BangForum[] {
  return FORUMS.slice(0, 8).map((f, i) => ({
    id: i + 1,
    name: f.name,
    avatar: f.avatar,
    members: parseCount(f.members),
    score: `${f.members} 关注`
  }))
}

function mockSearchThreads(args: {
  word: string
  page: number
  pageSize: number
  sort: SearchSort
}): SearchPage<ThreadSearchItem> {
  const stamp = now()
  const q = args.word.trim().toLowerCase()
  const hits = THREADS.map((t, idx) => ({ t, idx })).filter(
    ({ t }) => !q || t.title.toLowerCase().includes(q) || (t.excerpt ?? '').toLowerCase().includes(q)
  )
  return {
    hasMore: false,
    currentPage: args.page,
    items: hits.slice(0, args.pageSize).map(({ t, idx }) => {
      const fid = Math.max(1, FORUMS.findIndex((f) => f.id === t.forumId) + 1)
      return {
        tid: idx + 1,
        pid: 0,
        cid: 0,
        title: t.title,
        content: t.excerpt ?? '',
        createTime: stamp - secondsAgo(t.time),
        replyNum: t.replyCount ?? 0,
        likeNum: t.likes ?? 0,
        shareNum: 0,
        forumId: fid,
        forumName: FORUMS[fid - 1]?.name ?? t.forumId,
        author: {
          id: idx + 100,
          name: t.author ?? '贴吧网友',
          nickName: t.author ?? '贴吧网友',
          portrait: typeof t.authorAvatar === 'string' ? t.authorAvatar : ''
        },
        images: []
      }
    })
  }
}

function mockSearchForums(args: { word: string }): ForumSearchResult {
  const q = args.word.trim().toLowerCase()
  const matched = FORUMS.map((f, idx) => ({ f, fid: idx + 1 })).filter(
    ({ f }) => !q || f.name.toLowerCase().includes(q) || f.displayName.toLowerCase().includes(q)
  )
  const mapped = matched.map(({ f, fid }) => ({
    forumId: fid,
    forumName: f.name,
    forumNameShow: f.name,
    avatar: f.avatar,
    postNum: parseCount(f.postTotal),
    concernNum: parseCount(f.members),
    hasConcerned: false,
    intro: f.slogan ?? '',
    slogan: f.slogan ?? ''
  }))
  return { exact: mapped[0] ?? null, fuzzy: mapped.slice(1) }
}

function mockSearchUsers(): UserSearchResult {
  return { exact: null, fuzzy: [] }
}

function mockGetUserProfile(args: { uid: number }): UserHome {
  return {
    id: args.uid || 100,
    name: '贴吧用户',
    nickName: '贴吧用户',
    portrait: '',
    intro: '预览模式示例主页',
    sex: 0,
    tiebaUid: '888888',
    ipLocation: '本地预览',
    tbAge: '5.0年',
    levelId: 10,
    levelName: '十级',
    followCount: 12,
    fanCount: 34,
    agreeCount: 56,
    threadCount: 1,
    postCount: 2,
    forumCount: FORUMS.length,
    followed: false,
    bazhuTitle: '',
    godField: '',
    birthdayTime: 0,
    birthdayShown: false,
    recentPosts: []
  }
}

function mockGetUserThreads(): UserContentPage {
  return { author: null, items: [] }
}

function mockGetFollowForums(): FollowedForumsPage {
  return {
    hasMore: false,
    forums: FORUMS.map((f, i) => ({
      fid: i + 1,
      fname: f.name,
      level: f.level ?? 5,
      exp: f.xp ?? 100
    }))
  }
}

const MOCK_VERSION = 'v1.1.1-beta.1'

function mockGetAppAboutMeta(): AppAboutMeta {
  return {
    version: MOCK_VERSION,
    isPrereleaseBuild: true,
    repoUrl: 'https://github.com/accidentalid/UniTieba',
    releasesUrl: 'https://github.com/accidentalid/UniTieba/releases'
  }
}

function mockCheckAppUpdate(args: { channel: UpdateChannel }): UpdateCheckResult {
  const latest = args.channel === 'prerelease' ? MOCK_VERSION : 'v1.1.0'
  return {
    currentVersion: MOCK_VERSION,
    channel: args.channel,
    hasUpdate: false,
    latestVersion: latest,
    releaseName: `UniTieba ${latest}`,
    isPrerelease: args.channel === 'prerelease',
    publishedAt: null,
    notes: '',
    releaseUrl: 'https://github.com/accidentalid/UniTieba/releases',
    downloadUrl: null,
    latestPrereleaseVersion: MOCK_VERSION
  }
}

/** 安装假后端；重复调用会覆盖上一次的处理器。 */
export function installMockBackend(): void {
  mockCommands({
    getCurrentUser: () => null,
    getThreads: mockGetThreads,
    getForumDetail: mockGetForumDetail,
    getForumTabs: mockGetForumTabs,
    getPosts: mockGetPosts,
    getPersonalized: mockGetPersonalized,
    getHotThreads: mockGetHotThreads,
    getUserlike: mockGetUserlike,
    getTopicList: mockGetTopicList,
    getThreadBang: mockGetPersonalized,
    getForumBang: mockGetForumBang,
    searchThreads: mockSearchThreads,
    searchForums: mockSearchForums,
    searchUsers: mockSearchUsers,
    searchSuggest: () => [],
    getUserProfile: mockGetUserProfile,
    getUserThreads: mockGetUserThreads,
    getFollowForums: mockGetFollowForums,
    copyImage: () => null,
    saveImage: () => false,
    getAppAboutMeta: mockGetAppAboutMeta,
    checkAppUpdate: mockCheckAppUpdate
  })
}
