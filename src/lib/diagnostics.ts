/* 前端运行时异常、Vue 错误、未处理 Promise 拒绝及非预期命令错误的收集上报。 */
import type { App } from 'vue'
import { isTauri } from '@tauri-apps/api/core'
import { commands } from '../bindings'
import type { ApiError } from './api'

const THROTTLE_MS = 10_000
const RECENT_MAX = 64
const recent = new Map<string, number>()

let reporting = false
let installed = false
let lastPage = ''

function isTransientNetworkMessage(message: string): boolean {
  const lower = message.toLowerCase()
  return (
    lower.includes('timeout') ||
    lower.includes('timed out') ||
    lower.includes('connect') ||
    lower.includes('dns') ||
    message.includes('超时') ||
    message.includes('连接')
  )
}

/** 仅上报真正非预期的底层命令失败（排除未登录、参数校验、常规业务拒绝与断网超时）。 */
export function isUnexpectedApiError(err: Pick<ApiError, 'kind' | 'message'>): boolean {
  switch (err.kind) {
    case 'decode':
    case 'storage':
    case 'window':
    case 'invalid_url':
    case 'framework':
      return true
    case 'network':
      return !isTransientNetworkMessage(err.message)
    default:
      return false
  }
}

function activePageLabel(): string {
  return lastPage || '-'
}

function sendError(source: string, kind: string, message: string, stack?: string): void {
  if (!isTauri() || reporting) return
  const cleanMessage = message.trim()
  if (!cleanMessage) return

  const now = Date.now()
  const key = `${source}:${kind}:${cleanMessage.slice(0, 120)}`
  const prev = recent.get(key)
  if (prev !== undefined && now - prev < THROTTLE_MS) return

  if (recent.size >= RECENT_MAX) {
    const oldest = recent.keys().next().value
    if (oldest !== undefined) recent.delete(oldest)
  }
  recent.set(key, now)

  reporting = true
  void commands
    .logFrontendError({
      level: 'error',
      source,
      kind,
      page: activePageLabel(),
      message: cleanMessage.slice(0, 1000),
      stack: stack ? stack.slice(0, 4000) : null
    })
    .catch(() => undefined)
    .finally(() => {
      reporting = false
    })
}

/** 上报一条非预期的后端 IPC 错误（供 api.ts 调用）。 */
export function reportUnexpectedApiError(err: Pick<ApiError, 'kind' | 'message' | 'stack'>): void {
  if (!isUnexpectedApiError(err)) return
  sendError('ipc', err.kind, err.message, err.stack)
}

/** 同步当前活跃页面标识到后端诊断上下文（去重，无变化不发送）。 */
export function syncDiagnosticPage(page: string): void {
  const normalized = page.trim() || '-'
  if (normalized === lastPage) return
  lastPage = normalized
  if (!isTauri()) return
  void commands.setDiagnosticPage(normalized).catch(() => undefined)
}

function errorDetail(err: unknown): { kind: string; message: string; stack?: string } {
  if (err instanceof Error) {
    return {
      kind: err.name || 'Error',
      message: err.message || String(err),
      stack: err.stack
    }
  }
  if (typeof err === 'string') return { kind: 'String', message: err }
  try {
    return { kind: typeof err, message: JSON.stringify(err) }
  } catch {
    return { kind: typeof err, message: String(err) }
  }
}

/** 安装 Vue 与全局未捕获异常监听（应用生命期内只注册一次）。 */
export function installGlobalErrorHandlers(app: App): void {
  if (installed) return
  installed = true

  app.config.errorHandler = (err, _instance, info) => {
    const detail = errorDetail(err)
    const msg = info ? `[${info}] ${detail.message}` : detail.message
    sendError('vue', detail.kind, msg, detail.stack)
    console.error('[vue]', err)
  }

  if (typeof window !== 'undefined') {
    window.addEventListener('error', (event) => {
      const detail = event.error
        ? errorDetail(event.error)
        : { kind: 'window', message: event.message || 'Script error' }
      const loc = event.filename ? `\n@ ${event.filename}:${event.lineno}:${event.colno}` : ''
      sendError('window', detail.kind, detail.message, (detail.stack ?? '') + loc)
    })

    window.addEventListener('unhandledrejection', (event) => {
      const detail = errorDetail(event.reason)
      sendError('promise', detail.kind, detail.message, detail.stack)
    })
  }
}
