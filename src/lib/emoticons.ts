/* 贴吧表情表与解析：对照 Oolong EmoticonManager.kt / EmoticonUtil.kt（GPL-3.0）。
 *
 * 贴吧正文里表情有两种出现形式：
 * 1. PbContent type 2 / 11 的 emoji 碎片，带 id（如 `image_emoticon25`、裸 `image_emoticon`）和 desc（如 `滑稽`）；
 * 2. 纯文本里直接写的 `#(滑稽)`。
 *
 * 静态资源走贴吧官方 HTTPS CDN（`tb2.bdstatic.com`）；加载失败或未知 id 时由调用方回退为 `[描述]`。
 */

const EMOTICON_CDN = 'https://tb2.bdstatic.com/tb/editor/images/client'
const CLIENT_ID_RE = /^image_emoticon\d+$/
const TEXT_EMOTICON_RE = /#\(([\u4e00-\u9fa5\w~]+)\)/g

/** 默认表情名 → 图片 id 映射（照搬 Oolong DEFAULT_EMOTICON_MAPPING + EmoticonUtil 里的「噗」）。 */
const DEFAULT_EMOTICON_MAP: Readonly<Record<string, string>> = {
  呵呵: 'image_emoticon1',
  哈哈: 'image_emoticon2',
  吐舌: 'image_emoticon3',
  啊: 'image_emoticon4',
  酷: 'image_emoticon5',
  怒: 'image_emoticon6',
  开心: 'image_emoticon7',
  汗: 'image_emoticon8',
  泪: 'image_emoticon9',
  黑线: 'image_emoticon10',
  鄙视: 'image_emoticon11',
  不高兴: 'image_emoticon12',
  真棒: 'image_emoticon13',
  钱: 'image_emoticon14',
  疑问: 'image_emoticon15',
  阴险: 'image_emoticon16',
  吐: 'image_emoticon17',
  咦: 'image_emoticon18',
  委屈: 'image_emoticon19',
  花心: 'image_emoticon20',
  '呼~': 'image_emoticon21',
  笑眼: 'image_emoticon22',
  冷: 'image_emoticon23',
  太开心: 'image_emoticon24',
  滑稽: 'image_emoticon25',
  勉强: 'image_emoticon26',
  狂汗: 'image_emoticon27',
  乖: 'image_emoticon28',
  睡觉: 'image_emoticon29',
  惊哭: 'image_emoticon30',
  生气: 'image_emoticon31',
  惊讶: 'image_emoticon32',
  喷: 'image_emoticon33',
  爱心: 'image_emoticon34',
  心碎: 'image_emoticon35',
  玫瑰: 'image_emoticon36',
  礼物: 'image_emoticon37',
  彩虹: 'image_emoticon38',
  星星月亮: 'image_emoticon39',
  太阳: 'image_emoticon40',
  钱币: 'image_emoticon41',
  灯泡: 'image_emoticon42',
  茶杯: 'image_emoticon43',
  蛋糕: 'image_emoticon44',
  音乐: 'image_emoticon45',
  haha: 'image_emoticon46',
  胜利: 'image_emoticon47',
  大拇指: 'image_emoticon48',
  弱: 'image_emoticon49',
  OK: 'image_emoticon50',
  沙发: 'image_emoticon77',
  手纸: 'image_emoticon78',
  香蕉: 'image_emoticon79',
  便便: 'image_emoticon80',
  药丸: 'image_emoticon81',
  红领巾: 'image_emoticon82',
  蜡烛: 'image_emoticon83',
  三道杠: 'image_emoticon84',
  噗: 'image_emoticon89'
}

/** 运行时从帖子碎片里学到的新表情名 → 图片 id（对照 Oolong EmoticonManager.registerEmoticon）。 */
const learned = new Map<string, string>()

/** 裸 `image_emoticon` 对应第一张（滑稽之前的「呵呵」），照搬 Oolong normalizeEmoticonId。 */
export interface EmoticonOption {
  name: string
  id: string
  code: string
  url: string
}

/** 常用贴吧官方表情列表（供发帖 / 回帖表情选择器展示）。 */
export const DEFAULT_EMOTICONS: readonly EmoticonOption[] = Object.entries(DEFAULT_EMOTICON_MAP).map(([name, id]) => ({
  name,
  id,
  code: `#(${name})`,
  url: `${EMOTICON_CDN}/${id}.png`
}))

export function normalizeEmoticonId(id: string): string {
  const trimmed = id.trim()
  return trimmed === 'image_emoticon' ? 'image_emoticon1' : trimmed
}

/** 按表情名查 id（先查内置默认表，再查会话内学到的）。 */
export function emoticonIdByName(name: string): string | null {
  return DEFAULT_EMOTICON_MAP[name] ?? learned.get(name) ?? null
}

/** 从帖子碎片里记录新的表情名 → id，供后续 `#(名称)` 纯文本匹配使用。 */
export function registerEmoticon(id: string, desc: string): void {
  const realId = normalizeEmoticonId(id)
  const name = desc.trim()
  if (!name || !CLIENT_ID_RE.test(realId)) return
  if (!(name in DEFAULT_EMOTICON_MAP) && !learned.has(name)) {
    learned.set(name, realId)
  }
}

/** 构造贴吧客户端表情图片地址；不是合法客户端表情 id 且按描述也查不到时返回 null。 */
export function emoticonUrl(id: string, desc = ''): string | null {
  const realId = normalizeEmoticonId(id)
  if (CLIENT_ID_RE.test(realId)) return `${EMOTICON_CDN}/${realId}.png`
  const byName = desc ? emoticonIdByName(desc.trim()) : null
  return byName ? `${EMOTICON_CDN}/${byName}.png` : null
}

export type TextPiece = { type: 'text'; text: string } | { type: 'emoji'; id: string; desc: string; url: string }

/** 把纯文本里的 `#(表情名)` 切分成文字与已知表情图片；未收录的保持原样文本。 */
export function splitTextEmoticons(text: string): TextPiece[] {
  if (!text.includes('#(')) return [{ type: 'text', text }]
  const pieces: TextPiece[] = []
  let last = 0
  for (const match of text.matchAll(TEXT_EMOTICON_RE)) {
    const start = match.index ?? 0
    const name = match[1] ?? ''
    const id = emoticonIdByName(name)
    if (!id) continue
    if (start > last) pieces.push({ type: 'text', text: text.slice(last, start) })
    pieces.push({ type: 'emoji', id, desc: name, url: `${EMOTICON_CDN}/${id}.png` })
    last = start + match[0].length
  }
  if (!pieces.length) return [{ type: 'text', text }]
  if (last < text.length) pieces.push({ type: 'text', text: text.slice(last) })
  return pieces
}
