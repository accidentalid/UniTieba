import { computed, ref, watch } from 'vue'
import { isTauri } from '@tauri-apps/api/core'
import { commands, type UpdateCheckResult } from '../bindings'
import { call, errorMessage } from '../lib/api.ts'
import { settings, type UpdateChannel } from './settings.ts'

export const updateResult = ref<UpdateCheckResult | null>(null)
export const updateChecking = ref(false)
export const updateError = ref('')

// 手动检查只更新「关于」。关闭提示后，即便切换通道再次查到同一版本，本次启动也不重复提醒。
const dismissed = new Set<string>()
const noticeVersion = ref<string | null>(null)
export const updateNotice = computed(() => {
  const result = updateResult.value
  if (!settings.checkUpdatesOnStartup || !result?.hasUpdate || result.channel !== settings.updateChannel) return null
  return noticeVersion.value && noticeVersion.value === result.latestVersion ? result : null
})

export function dismissUpdateNotice(): void {
  const version = updateNotice.value?.latestVersion
  if (version) dismissed.add(version)
  noticeVersion.value = null
}

interface Check {
  channel: UpdateChannel
  manual: boolean
  automatic: boolean
}

let active: Check | null = null
let pending = Promise.resolve()

async function runCheck(check: Check): Promise<void> {
  updateChecking.value = true
  updateError.value = ''
  try {
    const result = await call(commands.checkAppUpdate(check.channel))
    if (active !== check) return
    updateResult.value = result
    const version = result.latestVersion
    if (check.automatic && result.hasUpdate && version && !dismissed.has(version)) noticeVersion.value = version
  } catch (err) {
    if (active !== check) return
    updateResult.value = null
    if (check.manual) updateError.value = errorMessage(err)
  } finally {
    if (active === check) {
      active = null
      updateChecking.value = false
    }
  }
}

function requestCheck(manual: boolean): Promise<void> {
  if (!isTauri() && import.meta.env.PROD) return Promise.resolve()
  const channel = settings.updateChannel
  if (active?.channel === channel) {
    // 自动和手动同时检查时共用一次请求，仍向手动检查的用户显示失败原因。
    active.manual ||= manual
    active.automatic ||= !manual
    return pending
  }
  active = { channel, manual, automatic: !manual }
  pending = runCheck(active)
  return pending
}

export function checkForUpdates(): Promise<void> {
  return requestCheck(true)
}

// 已发出的 IPC 不能撤回。切换通道或退出时，按请求身份丢弃迟到的结果和错误。
function resetChecks(): void {
  active = null
  updateChecking.value = false
  updateResult.value = null
  updateError.value = ''
  noticeVersion.value = null
}

export function startUpdateChecks(): () => void {
  const stop = watch(
    [() => settings.updateChannel, () => settings.checkUpdatesOnStartup],
    ([channel, enabled], [previousChannel]) => {
      if (channel !== previousChannel) resetChecks()
      if (enabled) {
        void requestCheck(false)
      } else {
        noticeVersion.value = null
        if (active?.manual) active.automatic = false
        else if (active) resetChecks()
      }
    },
    { immediate: true, flush: 'sync' }
  )
  return () => {
    stop()
    resetChecks()
    dismissed.clear()
  }
}
