/* 贴吧命令的前端统一入口。
 *
 * `src/bindings.ts`（tauri-specta 生成）里的命令返回
 *   `{ status: "ok", data } | { status: "error", error }`，
 * 而真实运行时里没走到命令体的失败会以字符串 reject（见 lib/ipc.ts）。
 * 这里统一成「成功给数据、失败抛 ApiError」，调用方只需要 try/catch。 */
import type { ErrorPayload } from '../bindings'
import { reportUnexpectedApiError } from './diagnostics'
import { isChinese } from './i18n.ts'
import { toErrorPayload, type CommandOutcome } from './ipc'

/** 命令失败。kind / code 来自后端的 TiebaError；framework 表示请求没走到命令体。 */
export class ApiError extends Error {
  readonly kind: string
  readonly code: number | null

  constructor(payload: ErrorPayload) {
    super(payload.message)
    this.name = 'ApiError'
    this.kind = payload.kind
    this.code = payload.code
  }

  /** 需要登录态的命令在游客状态下被后端直接拒绝。 */
  get needLogin(): boolean {
    return this.kind === 'unauthorized'
  }
}

/** 等待命令结果：成功返回 data，失败（error 位或 reject）一律抛 ApiError。 */
export async function call<T>(outcome: Promise<CommandOutcome<T>>): Promise<T> {
  let result: CommandOutcome<T>
  try {
    result = await outcome
  } catch (thrown) {
    const err = new ApiError(toErrorPayload(thrown))
    reportUnexpectedApiError(err)
    throw err
  }
  if (result.status === 'ok') return result.data
  const err = new ApiError(toErrorPayload(result.error))
  reportUnexpectedApiError(err)
  throw err
}

/** 任意失败值 → 一句话（toast 与错误态用）。 */
export function errorMessage(error: unknown): string {
  const { kind, code, message } = toErrorPayload(error)
  if (isChinese) return message
  // 仅翻译界面提示。保留 ApiError 原值供诊断和业务判断，贴吧的具体拒绝原因照原文显示。
  switch (kind) {
    case 'network':
      return 'Could not reach Tieba. Check your connection and try again.'
    case 'unauthorized':
      return 'Please log in again to continue.'
    case 'api':
      return `Tieba error ${code}: ${message.replace(/^贴吧接口错误 \[\d+\]:\s*/, '')}`
    case 'decode':
      return 'Could not read the response. Please try again.'
    case 'invalid_input':
      return 'Invalid input. Check your entries and try again.'
    case 'invalid_url':
      return 'This link is invalid or unsupported.'
    case 'storage':
      return 'Could not access local storage. Check your permissions and available space.'
    case 'window':
      return 'Could not open or update the window. Please try again.'
    default:
      return message
  }
}
