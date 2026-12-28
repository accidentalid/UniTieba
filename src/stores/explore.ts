/* 发现页数据：热议话题、帖子热榜、热门流频道分类。都是游客可读的单页接口，拉到一次就留着。 */
import { isChinese, t } from '../lib/i18n.ts'
import { reactive, shallowRef } from 'vue'
import { call } from '../lib/api'
import { commands, type BangForum, type FeedThread, type HotTab, type TopicItem } from '../bindings'

/** 热门流服务端下发的频道分类（全部始终放第一位，由页面拼上）。 */
export const hotTabs = shallowRef<HotTab[]>([])

// 频道代码与名称不一定对应。只翻译已知导航标签，原代码仍用于发请求。
const hotTabLabels = new Map([
  ['视频', 'Videos'],
  ['长更', 'Series'],
  ['游戏', 'Gaming'],
  ['数码', 'Tech'],
  ['动漫', 'Anime'],
  ['体育', 'Sports'],
  ['娱乐', 'Entertainment'],
  ['生活', 'Lifestyle'],
  ['汽车', 'Cars'],
  ['搞笑', 'Humor']
])

export function hotTabLabel(name: string): string {
  return isChinese ? name : (hotTabLabels.get(name) ?? name)
}

export function rememberHotTabs(tabs: HotTab[]): void {
  if (!tabs.length) return
  hotTabs.value = tabs.filter((t) => t.code && t.code !== 'all')
}

/** 帖子热榜的榜单代码（对照 Oolong `ThreadMeasure`：最多浏览 / 最多点赞）。 */
export const BANG_TABS = [
  { value: 'thread_uv_num', label: t('浏览', 'Views') },
  { value: 'thread_agree_num', label: t('点赞', 'Likes') }
] as const

export const topics = shallowRef<TopicItem[]>([])
let topicsRequest: Promise<void> | null = null

/** 拉热议话题；已在加载时不重复请求。失败时抛给调用方，下次调用会重试。 */
export function loadTopics(): Promise<void> {
  if (topicsRequest) return topicsRequest
  topicsRequest = call(commands.getTopicList())
    .then((list) => {
      topics.value = list
    })
    .finally(() => {
      topicsRequest = null
    })
  return topicsRequest
}

const bang = reactive<Record<string, FeedThread[]>>({})
const pending = new Set<string>()

/** 拉某个榜单；该榜已经有数据或正在加载时直接返回。 */
export async function loadThreadBang(code: string): Promise<void> {
  if (bang[code] || pending.has(code)) return
  pending.add(code)
  try {
    bang[code] = (await call(commands.getThreadBang(code))).items
  } finally {
    pending.delete(code)
  }
}

export function threadBang(code: string): FeedThread[] | undefined {
  return bang[code]
}

/** 吧热榜的榜单代码（对照 Oolong `ForumMeasure`：最多关注 / 最多发帖）。 */
export const FORUM_BANG_TABS = [
  { value: 'forum_like_num', label: t('关注', 'Followers') },
  { value: 'forum_post_num', label: t('发帖', 'Posts') }
] as const

const forumBangs = reactive<Record<string, BangForum[]>>({})
const pendingForums = new Set<string>()

export async function loadForumBang(code: string): Promise<void> {
  if (forumBangs[code] || pendingForums.has(code)) return
  pendingForums.add(code)
  try {
    forumBangs[code] = await call(commands.getForumBang(code))
  } finally {
    pendingForums.delete(code)
  }
}

export function forumBang(code: string): BangForum[] | undefined {
  return forumBangs[code]
}
