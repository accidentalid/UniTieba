/* 本地资料库：最近逛的吧、标签页标题要用的吧名 / 帖子标题、关注与签到状态。
 *
 * 最近访问存 localStorage；其余是内存缓存，登录 / 退出后清空重来。 */
import { computed, reactive, ref, watch } from 'vue'
import { call, errorMessage } from '../lib/api'
import { commands, type MSignResult, type SignForumResult } from '../bindings'
import { session } from './session'
import { toast } from './ui'
import { settings } from './settings.ts'

const RECENT_KEY = 'unitieba.recentForums.v1'
const HISTORY_KEY = 'unitieba.history.v1'
const RECENT_MAX = 12
const HISTORY_MAX = 200
const CACHE_MAX = 500
/** 关注列表 / 今日签到状态最多翻这么多页。 */
const PAGE_MAX = 20

/** 侧栏、标签页图标要的最小吧信息（avatar 可能是空串）。 */
export interface ForumRef {
  id: number
  name: string
  avatar: string
}

function isForumRef(value: unknown): value is ForumRef {
  if (typeof value !== 'object' || value === null) return false
  const { id, name, avatar } = value as Record<string, unknown>
  return typeof id === 'number' && typeof name === 'string' && typeof avatar === 'string'
}

function loadRecent(): ForumRef[] {
  try {
    const raw: unknown = JSON.parse(localStorage.getItem(RECENT_KEY) ?? '[]')
    return Array.isArray(raw) ? raw.filter(isForumRef) : []
  } catch {
    return []
  }
}

function saveRecent(): void {
  try {
    localStorage.setItem(RECENT_KEY, JSON.stringify(library.recent))
  } catch {
    // 存不下就算了，最近访问只是便利功能
  }
}

function evict(map: Map<number, unknown>): void {
  if (map.size <= CACHE_MAX) return
  const oldest = map.keys().next().value
  if (oldest !== undefined) map.delete(oldest)
}

export const library = reactive({
  recent: loadRecent(),
  forums: new Map<number, ForumRef>(),
  titles: new Map<number, string>(),
  /** 帖子所在的吧（tid → fid），给以帖子为根的标签页配吧头像。 */
  threadForums: new Map<number, number>(),
  /** 见过的用户（uid → 名字 / 头像），给用户主页的标签页标题和资料头兜底。 */
  users: new Map<number, UserRef>(),
  /** 关注的吧（fid）；null = 还没加载过，游客是空数组。 */
  followed: null as number[] | null,
  /** 今天已签到的吧（fid）；null = 还没加载过。 */
  signed: null as number[] | null,
  /** 我在该吧的等级和经验值（fid → 数值），随关注列表一起下发。 */
  levels: {} as Record<number, number>,
  exps: {} as Record<number, number>,
  /** 正在签到的吧（fid），防重复点击。 */
  signing: new Set<number>()
})

/* ---------- 吧与帖子的名字缓存 ---------- */

/** 记住一个吧：名字给标签页标题，头像给标签页图标和侧栏。 */
export function rememberForum(forum: ForumRef): void {
  const known = library.forums.get(forum.id)
  // 关注列表、吧内帖子列表都不带头像，已有的头像不丢
  library.forums.set(forum.id, forum.avatar || !known ? forum : { ...forum, avatar: known.avatar })
  evict(library.forums)
}

export function forumOf(id: number): ForumRef | undefined {
  return library.forums.get(id)
}

/** 吧名（标签页标题用）；没见过这个吧时给通用名。 */
export function forumName(id: number): string {
  return library.forums.get(id)?.name ?? '贴吧'
}

/** 记住帖子标题和所在吧（标签页用；打开时从列表卡片带过来，不用等详情回来）。 */
export function rememberThread(tid: number, title: string, forumId?: number): void {
  if (title) {
    library.titles.set(tid, title)
    evict(library.titles)
  }
  if (forumId !== undefined) {
    library.threadForums.set(tid, forumId)
    evict(library.threadForums)
  }
}

export function threadTitle(tid: number): string {
  return library.titles.get(tid) ?? '帖子'
}

export function threadForumOf(tid: number): number | undefined {
  return library.threadForums.get(tid)
}

/* ---------- 用户的名字缓存 ---------- */

/** 用户的最小信息（portrait 可能是空串）。 */
export interface UserRef {
  id: number
  name: string
  portrait: string
}

/** 记住一个用户：名字给用户主页的标签页标题；已有的头像不丢。 */
export function rememberUser(user: UserRef): void {
  const known = library.users.get(user.id)
  library.users.set(user.id, user.portrait || !known ? user : { ...user, portrait: known.portrait })
  evict(library.users)
}

export function userOf(id: number): UserRef | undefined {
  return library.users.get(id)
}

/** 用户名（标签页标题用）；没见过这个用户时给通用名。 */
export function userName(id: number): string {
  return library.users.get(id)?.name || '用户'
}

/* ---------- 最近访问 ---------- */

export const recentForums = computed(() => library.recent)

/** 进了吧页：置顶到最近访问并落盘。 */
export function touchForum(forum: ForumRef): void {
  rememberForum(forum)
  library.recent = [forum, ...library.recent.filter((x) => x.id !== forum.id)].slice(0, RECENT_MAX)
  saveRecent()
}

/* ---------- 吧内刚发的新帖 ---------- */

/** 吧 id → 该吧最近一次发出新帖的时间（Unix 毫秒）。吧页重新显示时比对它，决定要不要重拉列表。 */
const forumFresh = new Map<number, number>()

/** 在某个吧发出了新帖：记一笔，让打开着的吧页下次显示时刷新。 */
export function markForumFresh(forumId: number): void {
  forumFresh.set(forumId, Date.now())
}

/** 吧页上次拉取之后，这个吧有没有发过新帖。 */
export function forumFreshAfter(forumId: number, sinceMs: number): boolean {
  return (forumFresh.get(forumId) ?? 0) > sinceMs
}

/** 侧栏右键「从侧栏移除」：从最近访问里忘掉；下次再进这个吧会重新出现。 */
export function removeRecentForum(id: number): void {
  library.recent = library.recent.filter((x) => x.id !== id)
  saveRecent()
}

export function clearRecentForums(): void {
  library.recent = []
  saveRecent()
}

/* ---------- 浏览历史（只存本机） ---------- */

export interface HistoryEntry {
  tid: number
  title: string
  forumId: number
  forumName: string
  /** 最后一次看的时间（Unix 秒）。 */
  at: number
}

function isHistoryEntry(value: unknown): value is HistoryEntry {
  if (typeof value !== 'object' || value === null) return false
  const { tid, title, forumId, forumName, at } = value as Record<string, unknown>
  return (
    typeof tid === 'number' &&
    typeof title === 'string' &&
    typeof forumId === 'number' &&
    typeof forumName === 'string' &&
    typeof at === 'number'
  )
}

function loadHistory(): HistoryEntry[] {
  try {
    const raw: unknown = JSON.parse(localStorage.getItem(HISTORY_KEY) ?? '[]')
    return Array.isArray(raw) ? raw.filter(isHistoryEntry) : []
  } catch {
    return []
  }
}

function saveHistory(): void {
  try {
    localStorage.setItem(HISTORY_KEY, JSON.stringify(history.value))
  } catch {
    // 存不下就算了
  }
}

/** 看过的帖子，最近的在前。 */
export const history = ref<HistoryEntry[]>(loadHistory())

/** 进帖子页时记一笔；无痕模式下不记。 */
export function recordHistory(tid: number, title: string, forum: ForumRef | undefined): void {
  if (settings.incognito) return
  const entry: HistoryEntry = {
    tid,
    title,
    forumId: forum?.id ?? 0,
    forumName: forum?.name ?? '',
    at: Math.floor(Date.now() / 1000)
  }
  history.value = [entry, ...history.value.filter((x) => x.tid !== tid)].slice(0, HISTORY_MAX)
  saveHistory()
}

export function clearHistory(): void {
  history.value = []
  saveHistory()
}

/* ---------- 搜索历史（只存本机） ---------- */

const SEARCH_KEY = 'unitieba.searchHistory.v1'
const SEARCH_MAX = 8

function loadSearchHistory(): string[] {
  try {
    const raw: unknown = JSON.parse(localStorage.getItem(SEARCH_KEY) ?? '[]')
    return Array.isArray(raw) ? raw.filter((x): x is string => typeof x === 'string') : []
  } catch {
    return []
  }
}

function saveSearchHistory(): void {
  try {
    localStorage.setItem(SEARCH_KEY, JSON.stringify(searchHistory.value))
  } catch {
    // 存不下就算了
  }
}

/** 搜过的词，最近的在前。 */
export const searchHistory = ref<string[]>(loadSearchHistory())

export function pushSearchHistory(word: string): void {
  const key = word.trim()
  if (!key) return
  searchHistory.value = [key, ...searchHistory.value.filter((x) => x !== key)].slice(0, SEARCH_MAX)
  saveSearchHistory()
}

export function clearSearchHistory(): void {
  searchHistory.value = []
  saveSearchHistory()
}

/* ---------- 关注与签到（登录态） ---------- */

export function isFollowed(fid: number): boolean {
  return library.followed?.includes(fid) ?? false
}

export function isSigned(fid: number): boolean {
  return library.signed?.includes(fid) ?? false
}

export function isSigning(fid: number): boolean {
  return library.signing.has(fid)
}

/** 本吧等级（关注了的吧才有）；没有返回 undefined。 */
export function levelOf(fid: number): number | undefined {
  return library.levels[fid]
}

/** 我在该吧的经验值（关注了的吧才有）；没有返回 undefined。 */
export function expOf(fid: number): number | undefined {
  return library.exps[fid]
}

/** 关注了但今天还没签的吧。 */
export const unsignedForums = computed<ForumRef[]>(() => {
  const { followed, signed } = library
  if (!followed || !signed) return []
  return followed
    .filter((id) => !signed.includes(id))
    .map((id) => library.forums.get(id) ?? { id, name: String(id), avatar: '' })
})

async function loadFollowed(isStale: () => boolean): Promise<void> {
  const ids: number[] = []
  const levels: Record<number, number> = {}
  const exps: Record<number, number> = {}
  for (let page = 1; page <= PAGE_MAX; page++) {
    const data = await call(commands.getFollowForums(page, 100, null))
    if (isStale()) return
    for (const forum of data.forums) {
      ids.push(forum.fid)
      levels[forum.fid] = forum.level
      exps[forum.fid] = forum.exp
      rememberForum({ id: forum.fid, name: forum.fname, avatar: '' })
    }
    if (!data.hasMore) break
  }
  library.followed = ids
  library.levels = levels
  library.exps = exps
}

async function loadSignStatus(isStale: () => boolean): Promise<void> {
  const signed: number[] = []
  for (let page = 1; page <= PAGE_MAX; page++) {
    const data = await call(commands.getTodaySignList(page, 50))
    if (isStale()) return
    for (const forum of data.forums) {
      if (forum.signedToday) signed.push(forum.forumId)
      rememberForum({ id: forum.forumId, name: forum.forumName, avatar: forum.avatar })
    }
    if (!data.hasMore) break
  }
  library.signed = signed
}

function resetAccount(): void {
  library.followed = []
  library.signed = []
  library.levels = {}
  library.exps = {}
  library.signing.clear()
}

/** 拉关注列表与今日签到状态；游客清空。登录 / 退出（session.epoch 变化）时自动执行。 */
async function loadAccountState(): Promise<void> {
  if (!session.user) {
    resetAccount()
    return
  }
  // 请求期间登录态变了（退出 / 换账号）：这次的结果作废，新一轮会重新加载
  const epoch = session.epoch
  const isStale = () => epoch !== session.epoch
  library.followed = null
  library.signed = null
  await Promise.all([loadFollowed(isStale), loadSignStatus(isStale)])
}

watch([() => session.ready, () => session.epoch], () => {
  loadAccountState().catch(() => {
    // 网络失败就先空着，下次登录态变化或手动刷新时再拉
  })
})

/** 关注 / 取消关注一个吧，成功后就地更新列表。 */
export async function setFollowed(forum: ForumRef, on: boolean): Promise<void> {
  await call(on ? commands.followForum(forum.id) : commands.unfollowForum(forum.id))
  rememberForum(forum)
  if (!library.followed) library.followed = []
  library.followed = on
    ? [...new Set([forum.id, ...library.followed])]
    : library.followed.filter((id) => id !== forum.id)
}

export async function signOne(fid: number, fname: string): Promise<SignForumResult> {
  library.signing.add(fid)
  try {
    const result = await call(commands.signForum(fid, fname))
    if (library.signed && !library.signed.includes(fid)) library.signed = [...library.signed, fid]
    return result
  } finally {
    library.signing.delete(fid)
  }
}

/**
 * 一键签到。`forumIds` 只是走个形式：服务端会给该账号**全部关注的吧**签到，
 * 所以界面上必须先让用户确认。
 */
export async function signAll(forumIds: number[]): Promise<MSignResult> {
  const result = await call(commands.signForums(forumIds))
  const done = result.results.filter((item) => item.signed).map((item) => item.forumId)
  if (library.signed) library.signed = [...new Set([...library.signed, ...done])]
  return result
}

/** 一键签到（调用方负责先让用户确认），并把结果提示出来。 */
export async function signAllWithToast(): Promise<void> {
  try {
    const result = await signAll(unsignedForums.value.map((forum) => forum.id))
    const done = result.results.filter((item) => item.signed).length
    toast(done ? `已签到 ${done} 个吧` : (result.refusal ?? '没有签到成功的吧'), {
      icon: done ? 'checkCircle' : 'info',
      duration: 4000
    })
  } catch (err) {
    toast(errorMessage(err), { icon: 'info', duration: 4000 })
  }
}
