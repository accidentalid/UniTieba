import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises } from '@vue/test-utils'
import { commands, type UpdateChannel, type UpdateCheckResult } from '../src/bindings'
import { resetSettings, settings } from '../src/stores/settings.ts'
import {
  checkForUpdates,
  dismissUpdateNotice,
  startUpdateChecks,
  updateChecking,
  updateError,
  updateNotice,
  updateResult
} from '../src/stores/updates.ts'

vi.mock('../src/bindings', () => ({ commands: { checkAppUpdate: vi.fn() } }))

const check = vi.mocked(commands.checkAppUpdate)
let stop: () => void

function release(channel: UpdateChannel = 'stable', version = 'v2.0.0'): UpdateCheckResult {
  return {
    currentVersion: 'v1.0.0',
    channel,
    hasUpdate: version !== 'v1.0.0',
    latestVersion: version,
    releaseName: version,
    isPrerelease: version.includes('-'),
    publishedAt: null,
    notes: '',
    releaseUrl: 'https://github.com/accidentalid/UniTieba/releases',
    downloadUrl: null,
    latestPrereleaseVersion: null
  }
}

function deferCheck() {
  let finish!: (data: UpdateCheckResult) => void
  check.mockReturnValueOnce(
    new Promise((resolve) => {
      finish = (data) => resolve({ status: 'ok', data })
    })
  )
  return finish
}

beforeEach(() => {
  resetSettings()
  check.mockReset().mockImplementation(async (channel) => ({ status: 'ok' as const, data: release(channel) }))
})

afterEach(() => stop())

describe('启动更新检查', () => {
  it('在所选通道异步检查，启动与手动检查共用请求和结果', async () => {
    settings.updateChannel = 'prerelease'
    const finish = deferCheck()
    stop = startUpdateChecks()
    expect(updateChecking.value).toBe(true)
    const first = checkForUpdates()
    const second = checkForUpdates()
    expect(check).toHaveBeenCalledExactlyOnceWith('prerelease')
    const beta = release('prerelease', 'v2.0.0-beta.1')
    finish(beta)
    await Promise.all([first, second])
    expect(updateChecking.value).toBe(false)
    expect(updateNotice.value).toEqual(beta)
    expect(updateResult.value).toEqual(beta)
  })

  it('没有更新时不提示，自动检查失败时静默，手动检查失败有错误信息', async () => {
    check.mockResolvedValueOnce({ status: 'ok', data: release('stable', 'v1.0.0') })
    stop = startUpdateChecks()
    await flushPromises()
    expect(updateNotice.value).toBeNull()
    expect(updateResult.value?.hasUpdate).toBe(false)

    check.mockRejectedValueOnce(new Error('自动检查失败'))
    settings.updateChannel = 'prerelease'
    await flushPromises()
    expect(updateError.value).toBe('')
    expect(updateNotice.value).toBeNull()
    expect(updateChecking.value).toBe(false)

    check.mockResolvedValueOnce({ status: 'error', error: { kind: 'api', code: 429, message: '请稍后重试' } })
    await checkForUpdates()
    expect(updateError.value).toBe('请稍后重试')
    await checkForUpdates()
    expect(updateError.value).toBe('')
    expect(updateResult.value?.hasUpdate).toBe(true)
    expect(updateNotice.value).toBeNull()
  })

  it('关闭时不自动检查，切换通道清空旧结果，重新开启时检查新通道', async () => {
    settings.checkUpdatesOnStartup = false
    stop = startUpdateChecks()
    expect(check).not.toHaveBeenCalled()
    await checkForUpdates()
    expect(updateResult.value).toEqual(release())
    expect(updateNotice.value).toBeNull()
    settings.updateChannel = 'prerelease'
    expect(updateResult.value).toBeNull()
    expect(check).toHaveBeenCalledTimes(1)
    settings.checkUpdatesOnStartup = true
    await flushPromises()
    expect(check).toHaveBeenLastCalledWith('prerelease')
    expect(updateNotice.value).toEqual(release('prerelease'))
    settings.checkUpdatesOnStartup = false
    expect(updateNotice.value).toBeNull()
  })

  it('通道切走再切回，旧请求不能覆盖新结果或提前结束检查', async () => {
    const old = deferCheck()
    const preview = deferCheck()
    const current = deferCheck()
    stop = startUpdateChecks()
    settings.updateChannel = 'prerelease'
    settings.updateChannel = 'stable'
    old(release())
    await flushPromises()
    expect(updateChecking.value).toBe(true)
    expect(updateResult.value).toBeNull()
    current(release('stable', 'v3.0.0'))
    await flushPromises()
    preview(release('prerelease'))
    await flushPromises()
    expect(updateNotice.value?.latestVersion).toBe('v3.0.0')
  })

  it('关闭开关会丢弃尚未完成的自动检查，但保留手动检查', async () => {
    const old = deferCheck()
    stop = startUpdateChecks()
    settings.checkUpdatesOnStartup = false
    expect(updateChecking.value).toBe(false)
    old(release())
    await flushPromises()
    expect(updateResult.value).toBeNull()
    const finish = deferCheck()
    settings.checkUpdatesOnStartup = true
    const manual = checkForUpdates()
    settings.checkUpdatesOnStartup = false
    finish(release())
    await manual
    expect(updateResult.value).toEqual(release())
    expect(updateNotice.value).toBeNull()
  })

  it('本次关闭按版本生效，换通道不再提示同版，下次启动恢复提醒', async () => {
    stop = startUpdateChecks()
    await flushPromises()
    dismissUpdateNotice()
    expect(updateNotice.value).toBeNull()
    expect(updateResult.value).toEqual(release())
    settings.updateChannel = 'prerelease'
    await flushPromises()
    expect(updateNotice.value).toBeNull()
    check.mockResolvedValueOnce({ status: 'ok', data: release('stable', 'v3.0.0') })
    settings.updateChannel = 'stable'
    await flushPromises()
    expect(updateNotice.value?.latestVersion).toBe('v3.0.0')
    stop()
    stop = startUpdateChecks()
    await flushPromises()
    expect(updateNotice.value).toEqual(release())
  })

  it('卸载后停止监听，未完成的检查不再生效', async () => {
    const finish = deferCheck()
    stop = startUpdateChecks()
    stop()
    settings.updateChannel = 'prerelease'
    finish(release())
    await flushPromises()
    expect(check).toHaveBeenCalledTimes(1)
    expect(updateChecking.value).toBe(false)
    expect(updateResult.value).toBeNull()
  })
})
