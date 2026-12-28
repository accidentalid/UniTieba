/* 登录态：当前账号、BDUSS 登录、退出。扫码与浏览器登录的流程在 LoginModal 里，
 * 成功后都走这里的 adoptLogin()。 */
import { t } from '../lib/i18n.ts'
import { computed, reactive } from 'vue'
import { isTauri } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { call } from '../lib/api'
import { commands, type LoginOutcome, type SelfInfo } from '../bindings'
import { toast } from './ui'

export const session = reactive({
  user: null as SelfInfo | null,
  /** 启动时是否已经向后端问过当前账号（避免先闪一下「未登录」）。 */
  ready: false,
  /** 登录 / 退出后自增，依赖登录态的列表据此重新加载。 */
  epoch: 0
})

export const loggedIn = computed(() => session.user !== null)

let listeningSessionEvent = false

function ensureSessionListener(): void {
  if (listeningSessionEvent || !isTauri()) return
  listeningSessionEvent = true
  void listen<SelfInfo | null>('session-updated', (event) => {
    const next = event.payload
    const prevUid = session.user?.uid ?? null
    const nextUid = next?.uid ?? null
    session.user = next
    session.ready = true
    if (prevUid !== nextUid) session.epoch += 1
  }).catch(() => {
    listeningSessionEvent = false
  })
}

/** 向后端确认当前账号；浏览器预览（没有 Tauri）里会失败，按游客处理。 */
export async function refreshUser(): Promise<void> {
  ensureSessionListener()
  try {
    const next = await call(commands.getCurrentUser())
    const prevUid = session.user?.uid ?? null
    const nextUid = next?.uid ?? null
    session.user = next
    if (prevUid !== nextUid) session.epoch += 1
  } catch {
    session.user = null
  } finally {
    session.ready = true
  }
}

/** 登录成功（扫码 / 浏览器登录拿到 LoginOutcome 后都走这里）：更新会话，
 *  并触发依赖登录态的列表重新加载。 */
export function adoptLogin(outcome: LoginOutcome): SelfInfo {
  session.user = outcome.user
  session.ready = true
  session.epoch += 1
  if (!outcome.persisted) {
    toast(
      t(
        '登录已生效，但未能保存到系统凭据管理器（关闭重开后可能需重新登录）',
        'Logged in, but your system could not save your credentials. You may need to log in again next time.'
      ),
      {
        icon: 'info',
        duration: 5000
      }
    )
  }
  return outcome.user
}

export async function loginWithBduss(bduss: string): Promise<SelfInfo> {
  return adoptLogin(await call(commands.loginWithBduss(bduss)))
}

/** 退出登录。返回本机保存的凭据是否已清除（只读凭据存储清不掉时为 false）。 */
export async function logout(): Promise<boolean> {
  const cleared = await call(commands.logout())
  session.user = null
  session.epoch += 1
  return cleared
}
