/* 后端 DTO → 界面模型的映射。 */
import type { Comment, FeedThread, ThreadBrief, ThreadSearchItem } from '../bindings'

/** 列表卡片统一用 FeedThread 的形状：首页三种信息流本来就是它，
 *  吧内列表补上缺的字段后也转成它，卡片组件只需要认一种数据。 */
export type ThreadCard = FeedThread

/** 吧内帖子列表的一条 → 卡片。ThreadPage.forum 不带头像，吧头像由调用方补。 */
export function cardFromBrief(thread: ThreadBrief, forum: { id: number; name: string; avatar: string }): ThreadCard {
  return {
    id: thread.id,
    // 无标题的帖子（视频 / 图片流）标题留空，卡片用摘要兜底
    title: thread.title,
    summary: thread.summary,
    thumbnails: thread.thumbnails,
    forum,
    author: { id: thread.authorId, name: thread.authorName, avatar: thread.authorPortrait },
    replyNum: thread.replyNum,
    viewNum: thread.viewNum,
    agreeNum: thread.agree,
    lastReplyTime: thread.lastTime,
    isTop: thread.isTop,
    isGood: thread.isGood
  }
}

/** 搜索命中的一条 → 卡片。命中的可能是主题帖本身，也可能是帖里的某一层。 */
export function cardFromSearch(hit: ThreadSearchItem): ThreadCard {
  return {
    id: hit.tid,
    title: hit.title,
    summary: hit.content,
    thumbnails: hit.images.map((image) => image.bigPic || image.smallPic).filter(Boolean),
    // 搜索结果不带回吧头像
    forum: { id: hit.forumId, name: hit.forumName, avatar: '' },
    author: { id: hit.author.id, name: hit.author.nickName || hit.author.name, avatar: hit.author.portrait },
    replyNum: hit.replyNum,
    viewNum: 0,
    agreeNum: hit.likeNum,
    lastReplyTime: hit.createTime,
    isTop: false,
    isGood: false
  }
}

/** 楼层导航条的一行（已渲染的一层楼，文档顺序）。 */
export interface FloorNavItem {
  key: string
  floor: number
  mine: boolean
  author: string
  avatar: string
  isOp: boolean
  text: string
}

/** 楼层导航条底部的吧信息；当前账号在本吧的等级未知时为 null。 */
export interface FloorNavForum {
  name: string
  avatar: string
  level: number | null
}

/** 打开楼中楼面板的选项。 */
export interface SubReplyOptions {
  /** 点了哪条楼中楼（null = 只是展开楼中楼面板）。 */
  comment: Comment | null
  /** 聚焦这条对话的叙事线。 */
  narrative: boolean
  /** 打开后直接聚焦输入框（楼层的「回复」按钮）。 */
  focus: boolean
}
