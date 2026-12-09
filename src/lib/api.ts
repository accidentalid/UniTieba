/* 贴吧命令的前端统一入口。
 *
 * `src/bindings.ts`（tauri-specta 生成）里的命令返回
 *   `{ status: "ok", data } | { status: "error", error }`，
 * 而真实运行时里没走到命令体的失败会以字符串 reject（见 lib/ipc.ts）。
 * 这里统一成「成功给数据、失败抛 ApiError」，调用方只需要 try/catch。 */
import type { ErrorPayload } from '../bindings'
import { reportUnexpectedApiError } from './diagnostics'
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
  return toErrorPayload(error).message
}
