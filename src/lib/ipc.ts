/* 类型化命令结果在前端侧的统一收口。
 *
 * `src/bindings.ts` 由 tauri-specta 生成：命令返回
 *   `{ status: "ok", data } | { status: "error", error }`，
 * 类型上 error 是 ErrorPayload。但真实的 Tauri 运行时里，没走到命令体的失败
 * （参数反序列化失败、命令不存在、权限被拒）是以【字符串】reject 的，
 * 生成的包装只透传 Error 实例，于是这些字符串会原样出现在 error 位上。
 * mock 后端抛的是真正的 Error，所以在浏览器里测不出这一点，只有在应用内才会出现。
 * 调用方一律经 toErrorPayload 归一化，之后面对的永远是形状正确的 ErrorPayload。
 */
import { t } from './i18n.ts'
import type { ErrorPayload } from '../bindings'

/** 命令调用的原始结果。error 的真实形态不受类型约束，所以按 unknown 处理。 */
export type CommandOutcome<T> = { status: 'ok'; data: T } | { status: 'error'; error: unknown }

/** 形状正确时返回只含三个字段的 ErrorPayload，否则返回 null。 */
function asErrorPayload(value: unknown): ErrorPayload | null {
  if (typeof value !== 'object' || value === null || Array.isArray(value)) return null
  const { kind, code, message } = value as Record<string, unknown>
  if (typeof kind !== 'string' || kind === '') return null
  if (code !== null && typeof code !== 'number') return null
  if (typeof message !== 'string') return null
  return { kind, code, message }
}

/** 把任意失败值描述成一句话。 */
export function describeError(error: unknown): string {
  if (typeof error === 'string') return error
  if (error instanceof Error) return error.message
  if (typeof error === 'object' && error !== null && 'message' in error) {
    const message = (error as { message: unknown }).message
    if (typeof message === 'string') return message
  }
  try {
    return JSON.stringify(error) ?? String(error)
  } catch {
    // 循环引用之类的值 JSON.stringify 会抛错
    return String(error)
  }
}

/**
 * 把命令失败时的 error 位归一化成 ErrorPayload。
 *
 * 形状正确的 ErrorPayload 原样保留（只留三个字段）；其余的（运行时抛出的字符串、
 * Error 实例、畸形对象）一律归为 kind = "framework"——这是前端补充的类别，
 * 表示请求根本没走到 Rust 的命令体，没有业务码。
 */
export function toErrorPayload(error: unknown): ErrorPayload {
  const payload = asErrorPayload(error)
  if (payload) return payload
  const message = describeError(error).trim()
  return {
    kind: 'framework',
    code: null,
    message: message === '' ? t('未知的运行时错误', 'Unknown runtime error') : message
  }
}
