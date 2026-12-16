/* 展示用的格式化：计数、时间、头像地址。 */

/** 接口给的是吧名本身。即使原名以“吧”结尾，也保留原名再加展示后缀。 */
export function forumLabel(name: string): string {
  return name ? name + '吧' : '贴吧'
}

const WAN = 1e4
const YI = 1e8

/** 计数 → "1.2万" / "1.2亿"；不足一万原样显示，0 与异常值显示 0。 */
export function formatCount(n: number): string {
  if (!Number.isFinite(n) || n <= 0) return '0'
  if (n >= YI) return compact(n / YI) + '亿'
  if (n >= WAN) return compact(n / WAN) + '万'
  return String(Math.round(n))
}

function compact(value: number): string {
  return (value >= 100 ? String(Math.round(value)) : value.toFixed(1)).replace(/\.0$/, '')
}

const MINUTE = 60
const HOUR = 3600
const DAY = 86400

function pad2(n: number): string {
  return n < 10 ? `0${n}` : String(n)
}

/** Unix 秒 → 相对时间：刚刚 / N 分钟前 / N 小时前 / MM-DD / YYYY-MM-DD。 */
export function timeAgo(unix: number, now: number = Math.floor(Date.now() / 1000)): string {
  if (!unix || unix > now) return ''
  const diff = now - unix
  if (diff < MINUTE) return '刚刚'
  if (diff < HOUR) return `${Math.floor(diff / MINUTE)} 分钟前`
  if (diff < DAY) return `${Math.floor(diff / HOUR)} 小时前`
  const date = new Date(unix * 1000)
  const monthDay = `${pad2(date.getMonth() + 1)}-${pad2(date.getDate())}`
  return date.getFullYear() === new Date(now * 1000).getFullYear() ? monthDay : `${date.getFullYear()}-${monthDay}`
}

/** Unix 秒 → "2026/12/07 17:20"（帖子页用绝对时间）。 */
export function formatTime(unix: number): string {
  if (!unix) return ''
  const date = new Date(unix * 1000)
  const day = `${date.getFullYear()}/${pad2(date.getMonth() + 1)}/${pad2(date.getDate())}`
  return `${day} ${pad2(date.getHours())}:${pad2(date.getMinutes())}`
}

const AVATAR_HOST = 'https://gss0.bdstatic.com/6LZ1dD3d1sgCo2Kml5_Y_D3/sys/portrait/item'

/** 用户头像地址：portrait 标识拼到官方图床；已经是完整地址的原样返回。 */
export function avatarUrl(portrait: string): string {
  if (!portrait) return ''
  if (/^(?:https?:|data:|blob:)/i.test(portrait)) return portrait
  return `${AVATAR_HOST}/${portrait}`
}
