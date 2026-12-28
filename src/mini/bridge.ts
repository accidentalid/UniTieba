import { isTauri } from '@tauri-apps/api/core'
import { emitTo, listen } from '@tauri-apps/api/event'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { commands } from '../bindings.ts'
import { call } from '../lib/api.ts'
import { t } from '../lib/i18n.ts'
import {
  TO_MAIN,
  TO_CHILD,
  type ChildMessage,
  type ComposerState,
  type DockState,
  type HostMessage,
  type MiniPage,
  type PageRequest,
  type MiniContext
} from './model.ts'

export const nativeMini = isTauri()
export function notify(msg: ChildMessage) {
  return nativeMini ? emitTo('main', TO_MAIN, msg) : Promise.resolve()
}
export function hover(inside: boolean) {
  if (nativeMini) void call(commands.miniHover(inside)).catch(() => undefined)
}

export function connect(
  onContext: (context: MiniContext) => void,
  onDock: (state: DockState) => void,
  onComposer: (state: ComposerState) => void
) {
  const requests = new Map<string, { resolve: (data: MiniPage) => void; reject: (error: Error) => void }>()
  const dispose: (() => void)[] = []
  let epoch = 0
  let disposed = false
  function clear() {
    for (const request of requests.values()) request.reject(new Error(t('窗口已重置', 'Window reset')))
    requests.clear()
  }
  async function start() {
    if (!nativeMini) return
    const stop = await listen<HostMessage>(
      TO_CHILD,
      ({ payload }) => {
        if (disposed) return
        if (payload.type === 'context') {
          if (payload.context.epoch < epoch) return
          if (epoch !== payload.context.epoch) clear()
          epoch = payload.context.epoch
          onContext(payload.context)
          return
        }
        if (payload.epoch !== epoch) return
        if (payload.type === 'composer') return onComposer(payload)
        const request = requests.get(payload.id)
        if (payload.data) request?.resolve(payload.data)
        else request?.reject(new Error(payload.error || t('加载失败', 'Could not load content')))
      },
      { target: 'mini' }
    )
    const dock = await listen<DockState>('mini-docked', ({ payload }) => onDock(payload), { target: 'mini' })
    if (disposed) {
      stop()
      dock()
      return
    }
    dispose.push(stop, dock)
    await notify({ type: 'ready' })
  }
  async function load(request: PageRequest): Promise<MiniPage> {
    if (import.meta.env.DEV && !nativeMini) {
      const { fetchMiniPage } = await import('./data.ts')
      return fetchMiniPage(request)
    }
    const id = crypto.randomUUID()
    let timer = 0
    try {
      return await new Promise<MiniPage>((resolve, reject) => {
        requests.set(id, { resolve, reject })
        timer = window.setTimeout(
          () => reject(new Error(t('加载超时，请刷新重试', 'Timed out. Refresh to try again.'))),
          30000
        )
        void notify({ type: 'load', id, epoch, request }).catch(reject)
      })
    } finally {
      clearTimeout(timer)
      requests.delete(id)
    }
  }
  return {
    start,
    load,
    stop() {
      disposed = true
      for (const stop of dispose) stop()
      clear()
    },
    window: nativeMini ? getCurrentWindow() : null
  }
}
