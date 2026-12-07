/* ==========================================================================
   Content store — sign-in, likes, favourites, archives, collections, messages,
   reading history, search history, block keywords
   ========================================================================== */
import { reactive, computed } from 'vue'
import {
  FORUMS,
  THREADS,
  INITIAL_MESSAGES,
  INITIAL_FAVORITES,
  INITIAL_ARCHIVES,
  INITIAL_COLLECTIONS
} from '../lib/data.js'
import { settings } from './settings.js'
import { toast, showLoading, hideLoading } from './ui'

const threadMap = Object.fromEntries(THREADS.map((t) => [t.id, t]))
const forumMap = Object.fromEntries(FORUMS.map((f) => [f.id, f]))

const now = '2026/12/07 17:20'

function threadState(t) {
  const fav = INITIAL_FAVORITES.find((f) => f.threadId === t.id)
  const arc = INITIAL_ARCHIVES.find((a) => a.threadId === t.id)
  return {
    liked: false,
    likes: t.likes,
    favoriteAt: fav ? fav.savedAt : null,
    archivedAt: arc ? arc.archivedAt : null,
    archiveSize: arc ? arc.size : null,
    readFloor: 0,
    userReplies: []
  }
}

export const content = reactive({
  forums: Object.fromEntries(FORUMS.map((f) => [f.id, { signed: f.signed, signing: false, followed: f.signed }])),
  threads: Object.fromEntries(THREADS.map((t) => [t.id, threadState(t)])),
  recentForumIds: [
    'csgo',
    'vct',
    'steam',
    'linuxgame',
    'kangya',
    'cyberpunk',
    'phone',
    'gwy',
    'whut',
    'apex',
    'qiandai',
    'ruozhi'
  ],
  collections: INITIAL_COLLECTIONS.map((c) => ({ ...c })),
  messages: JSON.parse(JSON.stringify(INITIAL_MESSAGES)),
  historyRecords: [],
  searchHistory: ['康康 残局', 'CS2 准星 参数', 'Proton 反作弊', '冬季特卖 史低'],
  blockKeywords: ['孙笑川', '引流'],
  hotRankType: 'views',
  feedSeed: 0 // bump to "refresh" the recommended feed
})

/* ---------- lookups ---------- */
export const forum = (id) => forumMap[id] || null
export const thread = (id) => threadMap[id] || null
export const ts = (id) => content.threads[id]
export const forumState = (id) => content.forums[id]

export function threadsOf(forumId, { includePinned = true } = {}) {
  return THREADS.filter((t) => t.forumId === forumId && (includePinned || !t.isPinned))
}

export function feed(channel) {
  if (channel === 'following') {
    return THREADS.filter((t) => t.feedChannel.includes('following'))
  }
  if (channel === 'hot') {
    return [...THREADS].filter((t) => !t.isPinned).sort((a, b) => (parseInt(b.views) || 0) - (parseInt(a.views) || 0))
  }
  return THREADS.filter((t) => t.feedChannel.includes('recommended'))
}

export function searchThreads(q, scope = 'all') {
  const k = q.trim().toLowerCase()
  if (!k) return []
  return THREADS.filter(
    (t) =>
      !t.isPinned &&
      (t.title.toLowerCase().includes(k) ||
        t.excerpt.toLowerCase().includes(k) ||
        (scope === 'all' && t.floors.some((f) => f.text.toLowerCase().includes(k))))
  )
}

export function searchForums(q) {
  const k = q.trim().toLowerCase()
  if (!k) return []
  return FORUMS.filter((f) => f.displayName.toLowerCase().includes(k) || f.name.toLowerCase().includes(k))
}

/* ---------- recent / followed forums ---------- */
export const recentForums = computed(() => content.recentForumIds.map((id) => forumMap[id]).filter(Boolean))

export function touchForum(id) {
  content.recentForumIds = [id, ...content.recentForumIds.filter((x) => x !== id)].slice(0, 12)
  content.forums[id].followed = true
}

/** 侧栏右键「从侧栏移除」：从最近访问里忘掉；下次再进这个吧会重新出现。 */
export function removeRecentForum(id) {
  content.recentForumIds = content.recentForumIds.filter((x) => x !== id)
  toast(`已从侧栏移除 ${forumMap[id].displayName}`, { icon: 'info' })
}

export function followForum(id, on = !content.forums[id].followed) {
  content.forums[id].followed = on
  if (on) touchForum(id)
  else content.recentForumIds = content.recentForumIds.filter((x) => x !== id)
  toast(on ? `已关注 ${forumMap[id].displayName}` : `已取消关注 ${forumMap[id].displayName}`, {
    icon: on ? 'checkCircle' : 'info'
  })
}

/* ---------- sign-in ---------- */
export function signForum(id) {
  const s = content.forums[id]
  if (!s || s.signed || s.signing) return
  s.signing = true
  setTimeout(() => {
    s.signing = false
    s.signed = true
    toast(`${forumMap[id].displayName} 签到成功 +8 经验`, { icon: 'signIn' })
  }, 650)
}

export function signAll() {
  const pending = FORUMS.filter((f) => content.forums[f.id].followed && !content.forums[f.id].signed)
  if (!pending.length) {
    toast('今天都已经签过到了', { icon: 'info' })
    return
  }
  pending.forEach((f, i) => setTimeout(() => signForum(f.id), i * 90))
}

export const unsignedCount = computed(
  () => FORUMS.filter((f) => content.forums[f.id].followed && !content.forums[f.id].signed).length
)

/* ---------- thread interactions ---------- */
export function toggleLike(threadId) {
  const s = ts(threadId)
  if (!s) return
  s.liked = !s.liked
  s.likes += s.liked ? 1 : -1
}

export function toggleFavorite(threadId) {
  const s = ts(threadId)
  s.favoriteAt = s.favoriteAt ? null : now
  toast(s.favoriteAt ? '已收藏，可在「我的 → 收藏」查看' : '已取消收藏', {
    icon: s.favoriteAt ? 'favoriteFilled' : 'info'
  })
}

export function toggleArchive(threadId) {
  const s = ts(threadId)
  if (s.archivedAt) {
    s.archivedAt = null
    s.archiveSize = null
    toast('已删除离线归档', { icon: 'delete' })
    return
  }
  showLoading('正在归档…')
  setTimeout(() => {
    hideLoading()
    s.archivedAt = now
    s.archiveSize = '1.8 MB（含离线图片）'
    toast('已离线归档，断网也能看', { icon: 'hardDrive' })
  }, 700)
}

export function toggleThreadInCollection(threadId, collectionId) {
  const col = content.collections.find((c) => c.id === collectionId)
  if (!col) return
  if (col.threadId === threadId) {
    col.threadId = null
    toast(`已从「${col.title}」移除`, { icon: 'info' })
  } else {
    col.threadId = threadId
    toast(`已加入集锦「${col.title}」`, { icon: 'collections' })
  }
}

export function addCollection(title) {
  const id = `col-${Date.now()}`
  content.collections.push({ id, title, threadId: null, avatar: null })
  return id
}

export function removeCollection(id) {
  const i = content.collections.findIndex((c) => c.id === id)
  if (i >= 0) content.collections.splice(i, 1)
}

export const favorites = computed(() =>
  THREADS.filter((t) => content.threads[t.id].favoriteAt).map((t) => ({
    thread: t,
    savedAt: content.threads[t.id].favoriteAt
  }))
)

export const archives = computed(() =>
  THREADS.filter((t) => content.threads[t.id].archivedAt).map((t) => ({
    thread: t,
    archivedAt: content.threads[t.id].archivedAt,
    size: content.threads[t.id].archiveSize
  }))
)

/* ---------- reading history ---------- */
export function recordHistory(threadId) {
  if (settings.incognito) return
  const i = content.historyRecords.findIndex((h) => h.threadId === threadId)
  if (i >= 0) content.historyRecords.splice(i, 1)
  content.historyRecords.unshift({ threadId, at: Date.now() })
  if (content.historyRecords.length > 50) content.historyRecords.length = 50
}

export function clearHistory() {
  content.historyRecords = []
  toast('浏览历史已清空', { icon: 'delete' })
}

/* ---------- reply ---------- */
export function addReply(threadId, floorNo, text, replyTo) {
  const s = ts(threadId)
  const r = {
    id: `ur-${Date.now()}`,
    floorNo,
    text: text.trim(),
    time: '刚刚',
    replyTo: replyTo || null
  }
  s.userReplies.push(r)
  toast('回复成功', { icon: 'send' })
  return r
}

/* ---------- messages ---------- */
export const unreadCount = computed(
  () =>
    content.messages.replies.filter((m) => m.unread).length +
    content.messages.mentions.filter((m) => m.unread).length +
    content.messages.likes.filter((m) => m.unread).length
)

export function markAllRead() {
  for (const list of Object.values(content.messages)) list.forEach((m) => (m.unread = false))
}

/* ---------- search history ---------- */
export function pushSearchHistory(q) {
  const k = q.trim()
  if (!k) return
  content.searchHistory = [k, ...content.searchHistory.filter((x) => x !== k)].slice(0, 8)
}

export function clearSearchHistory() {
  content.searchHistory = []
  toast('搜索历史已清空', { icon: 'delete' })
}

/* ---------- block rules ---------- */
export function toggleBlockKeyword(kw) {
  const k = kw.trim()
  if (!k) return
  const i = content.blockKeywords.indexOf(k)
  if (i >= 0) content.blockKeywords.splice(i, 1)
  else content.blockKeywords.push(k)
}

export function refreshFeed() {
  content.feedSeed++
}
