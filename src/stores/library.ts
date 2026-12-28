/* 本地资料库：最近逛的吧、标签页标题要用的吧名 / 帖子标题、关注与签到状态。
 *
 * 三类历史按本机账号隔离保存。名称和头像只在内存中缓存。 */
import { t } from '../lib/i18n.ts'
import { computed, reactive, ref, watch } from 'vue'
import { call, errorMessage } from '../lib/api'
import { commands, type MSignResult, type SignForumResult } from '../bindings'
import { session } from './session'
import { toast } from './ui'
import { settings } from './settings.ts'

const RECENT_MAX = 12
const HISTORY_MAX = 200
const SEARCH_MAX = 8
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

// 启动时不提前展示游客数据，也不把还在校验的账号当作游客。
const owner = computed(() => (session.ready ? String(session.user?.uid ?? 'guest') : null))
export const recordingOwner = computed(() => (settings.incognito ? null : owner.value))
type ListName = 'recentForums' | 'history' | 'searchHistory'

function readList<T>(key: string, valid: (item: unknown) => item is T): T[] {
  try {
    const raw: unknown = JSON.parse(localStorage.getItem(key) ?? '[]')
    return Array.isArray(raw) ? raw.filter(valid) : []
  } catch {
    return []
  }
}

function saveList(name: ListName, items: readonly unknown[]): boolean {
  if (!owner.value) return false
  try {
    localStorage.setItem(`unitieba.${name}.v2.${owner.value}`, JSON.stringify(items))
    return true
  } catch {
    return false
  }
}

function evict(map: Map<number, unknown>): void {
  if (map.size <= CACHE_MAX) return
  const oldest = map.keys().next().value
  if (oldest !== undefined) map.delete(oldest)
}

export const library = reactive({
  recent: [] as ForumRef[],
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
  // 启动后最近访问先于网络数据恢复，右键菜单和标签页可以直接使用本账号的记录。
  return library.forums.get(id) ?? library.recent.find((forum) => forum.id === id)
}

/** 吧名（标签页标题用）；没见过这个吧时给通用名。 */
export function forumName(id: number): string {
  return forumOf(id)?.name ?? t('贴吧', 'Forum')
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
  return library.titles.get(tid) ?? t('帖子', 'Thread')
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
  return library.users.get(id)?.name || t('用户', 'User')
}

/* ---------- 最近访问 ---------- */

export const recentForums = computed(() => library.recent)

/** 进了吧页：置顶到最近访问并落盘。 */
export function touchForum(forum: ForumRef, visitOwner = recordingOwner.value): void {
  rememberForum(forum)
  if (!visitOwner || visitOwner !== recordingOwner.value) return
  library.recent = [forum, ...library.recent.filter((x) => x.id !== forum.id)].slice(0, RECENT_MAX)
  saveList('recentForums', library.recent)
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
  saveList('recentForums', library.recent)
}

export function clearRecentForums(): void {
  library.recent = []
  saveList('recentForums', library.recent)
}

/* ---------- 浏览历史（只存本机） ---------- */

export interface HistoryEntry {
  /** 以 pid 定位。展示楼号时保留服务端的原始编号。 */
  postId?: number
  floor?: number
  tid: number
  title: string
  forumId: number
  forumName: string
  /** 最后一次看的时间（Unix 秒）。 */
  at: number
}

function isHistoryEntry(value: unknown): value is HistoryEntry {
  if (typeof value !== 'object' || value === null) return false
  const { tid, title, forumId, forumName, at, postId, floor } = value as Record<string, unknown>
  return (
    typeof tid === 'number' &&
    typeof title === 'string' &&
    typeof forumId === 'number' &&
    typeof forumName === 'string' &&
    (postId === undefined || (typeof postId === 'number' && Number.isSafeInteger(postId) && postId > 0)) &&
    (floor === undefined || (typeof floor === 'number' && Number.isSafeInteger(floor) && floor > 0)) &&
    typeof at === 'number'
  )
}

/** 看过的帖子，最近的在前。 */
export const history = ref<HistoryEntry[]>([])

/** 进帖子页时记一笔；无痕模式下不记。 */
export function recordHistory(
  tid: number,
  title: string,
  forum: ForumRef | undefined,
  visitOwner = recordingOwner.value
): void {
  if (!visitOwner || visitOwner !== recordingOwner.value) return
  const entry: HistoryEntry = {
    ...history.value.find((item) => item.tid === tid),
    tid,
    title,
    forumId: forum?.id ?? 0,
    forumName: forum?.name ?? '',
    at: Math.floor(Date.now() / 1000)
  }
  history.value = [entry, ...history.value.filter((x) => x.tid !== tid)].slice(0, HISTORY_MAX)
  saveList('history', history.value)
}

/** 只更新原访问所属的现有记录。清空后、切换账号或开启无痕时，迟到的滚动事件不得写回。 */
export function saveReadingProgress(
  tid: number,
  postId: number,
  floor: number,
  visitOwner: typeof recordingOwner.value
): void {
  if (
    !visitOwner ||
    visitOwner !== recordingOwner.value ||
    !Number.isSafeInteger(postId) ||
    postId <= 0 ||
    !Number.isSafeInteger(floor) ||
    floor <= 0
  )
    return
  const entry = history.value.find((item) => item.tid === tid)
  if (!entry || (entry === history.value[0] && entry.postId === postId && entry.floor === floor)) return
  history.value = [
    { ...entry, postId, floor, at: Math.floor(Date.now() / 1000) },
    ...history.value.filter((item) => item.tid !== tid)
  ]
  saveList('history', history.value)
}

export function clearHistory(): void {
  history.value = []
  saveList('history', history.value)
}

/* ---------- 搜索历史（只存本机） ---------- */

/** 搜过的词，最近的在前。 */
export const searchHistory = ref<string[]>([])

export function pushSearchHistory(word: string): void {
  const key = word.trim()
  if (!key || !recordingOwner.value) return
  searchHistory.value = [key, ...searchHistory.value.filter((x) => x !== key)].slice(0, SEARCH_MAX)
  saveList('searchHistory', searchHistory.value)
}

export function clearSearchHistory(): void {
  searchHistory.value = []
  saveList('searchHistory', searchHistory.value)
}

function readLists(suffix: string) {
  return {
    recent: readList(`unitieba.recentForums.${suffix}`, isForumRef),
    threads: readList(`unitieba.history.${suffix}`, isHistoryEntry),
    queries: readList(`unitieba.searchHistory.${suffix}`, (s): s is string => typeof s === 'string')
  }
}

watch(
  owner,
  (id) => {
    const lists = id ? readLists(`v2.${id}`) : null
    library.recent = lists?.recent.slice(0, RECENT_MAX) ?? []
    history.value = lists?.threads.slice(0, HISTORY_MAX) ?? []
    searchHistory.value = lists?.queries.slice(0, SEARCH_MAX) ?? []
  },
  { immediate: true, flush: 'sync' }
)

// v1 没有记录所属账号。只有用户在设置中明确选择后才归入当前账号。
function hasOldLists(): boolean {
  const { recent, threads, queries } = readLists('v1')
  return !!(recent.length || threads.length || queries.length)
}
export const hasLegacyHistory = ref(hasOldLists())

export function migrateLegacyHistory(): boolean {
  if (!recordingOwner.value) return false
  const old = readLists('v1')
  const recent = [...library.recent, ...old.recent.filter((f) => !library.recent.some((r) => r.id === f.id))].slice(
    0,
    RECENT_MAX
  )
  const threads = [...history.value, ...old.threads.filter((t) => !history.value.some((r) => r.tid === t.tid))]
    .sort((a, b) => b.at - a.at)
    .slice(0, HISTORY_MAX)
  const queries = [...new Set([...searchHistory.value, ...old.queries])].slice(0, SEARCH_MAX)
  if (!saveList('recentForums', recent) || !saveList('history', threads) || !saveList('searchHistory', queries))
    return false
  library.recent = recent
  history.value = threads
  searchHistory.value = queries
  return clearLegacyHistory()
}

export function clearLegacyHistory(): boolean {
  try {
    for (const name of ['recentForums', 'history', 'searchHistory']) localStorage.removeItem(`unitieba.${name}.v1`)
    hasLegacyHistory.value = false
    return true
  } catch {
    return false
  }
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

/** 登录且关注、签到状态都已加载，才显示签到操作。 */
export const forumStatusReady = computed(() => !!session.user && library.followed !== null && library.signed !== null)

export const followedForums = computed<ForumRef[]>(() =>
  (library.followed ?? []).map((id) => forumOf(id) ?? { id, name: String(id), avatar: '' })
)

/** 关注了但今天还没签的吧。 */
export const unsignedForums = computed(() => {
  if (!library.signed) return []
  const signed = new Set(library.signed)
  return followedForums.value.filter((forum) => !signed.has(forum.id))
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
    toast(
      done
        ? t(`已签到 ${done} 个吧`, `Checked in to ${done} ${done === 1 ? 'forum' : 'forums'}`)
        : (result.refusal ?? t('没有签到成功的吧', 'Could not check in to any forums')),
      {
        icon: done ? 'checkCircle' : 'info',
        duration: 4000
      }
    )
  } catch (err) {
    toast(errorMessage(err), { icon: 'info', duration: 4000 })
  }
}
