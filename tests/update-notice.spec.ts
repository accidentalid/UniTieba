import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { nextTick } from 'vue'
import UpdateNotice from '../src/components/shell/UpdateNotice.vue'
import UpdateModal from '../src/components/overlays/modals/UpdateModal.vue'
import { commands, type UpdateCheckResult } from '../src/bindings'
import { openExternal } from '../src/lib/external'
import { resetSettings, settings } from '../src/stores/settings'
import { closeOverlays, ui } from '../src/stores/ui'
import { startUpdateChecks } from '../src/stores/updates'

vi.mock('../src/lib/external', () => ({ openExternal: vi.fn() }))
const release: UpdateCheckResult = {
  currentVersion: 'v1.1.0',
  channel: 'prerelease',
  hasUpdate: true,
  latestVersion: 'v1.1.1-beta.1',
  releaseName: null,
  isPrerelease: true,
  publishedAt: null,
  notes: '### 改动\n**更新** <b>提醒</b>\n---\n平台说明',
  releaseUrl: 'https://example.org/release',
  downloadUrl: 'https://example.org/setup.exe',
  latestPrereleaseVersion: null
}
let stop: () => void
enableAutoUnmount(afterEach)
beforeEach(async () => {
  resetSettings()
  ui.appWidth = 1200
  settings.updateChannel = 'prerelease'
  vi.spyOn(commands, 'checkAppUpdate').mockResolvedValue({ status: 'ok', data: release })
  stop = startUpdateChecks()
  await flushPromises()
})
afterEach(() => {
  stop()
  closeOverlays()
  vi.restoreAllMocks()
  vi.clearAllMocks()
})

it('先展示版本与更新说明，用户确认后才打开浏览器，稍后再说只关闭本次提醒', async () => {
  const notice = mount(UpdateNotice)
  expect(notice.get('.update-head').text()).toContain('预览版v1.1.1-beta.1')
  await notice.get('.update-now').trigger('click')
  expect(ui.modal).toMatchObject({ type: 'update', release })
  const detail = mount(UpdateModal, { props: { release } })
  expect(detail.get('p').text()).toBe('改动\n更新 <b>提醒</b>')
  expect(detail.find('p b').exists()).toBe(false)
  expect(openExternal).not.toHaveBeenCalled()
  await detail.get('.btn-primary').trigger('click')
  expect(openExternal).toHaveBeenCalledWith(release.downloadUrl)
  await detail.get('footer .btn').trigger('click')
  expect(settings.checkUpdatesOnStartup).toBe(true)
  expect(ui.modal).toBeNull()
  expect(notice.find('.update-anchor').exists()).toBe(false)
})

it('没有合适安装包时打开发布页', async () => {
  const detail = mount(UpdateModal, { props: { release: { ...release, downloadUrl: null } } })
  await detail.get('.btn-primary').trigger('click')
  expect(openExternal).toHaveBeenCalledWith(release.releaseUrl)
})

it('收起后可悬停、键盘关闭和点击，收展过程中复用主按钮', async () => {
  const notice = mount(UpdateNotice, { attachTo: document.body })
  const button = notice.get('.update-now').element
  ui.appWidth = 720
  await nextTick()
  expect(notice.get('.update-trigger').element).toBe(button)
  await notice.get('.update-anchor').trigger('pointerenter')
  expect(notice.get('.update-trigger').attributes('aria-expanded')).toBe('true')
  await notice.get('.update-popup .update-x').trigger('keydown', { key: 'Escape' })
  expect(document.activeElement).toBe(button)
  expect(ui.popover).toBeNull()
  await notice.get('.update-trigger').trigger('click')
  expect(notice.find('.update-popup').exists()).toBe(true)
  ui.appWidth = 1200
  await nextTick()
  expect(ui.popover).toBeNull()
  await notice.get('.update-x').trigger('click')
  expect(notice.find('.update-anchor').exists()).toBe(false)
})

it('不抢占其他浮窗，关闭启动检查时隐藏提醒，重新开启后再次检查', async () => {
  settings.navExpanded = false
  const notice = mount(UpdateNotice)
  ui.popover = 'search'
  await notice.get('.update-anchor').trigger('pointerenter')
  expect(ui.popover).toBe('search')
  await notice.get('.update-trigger').trigger('click')
  await notice.get('.update-popup .update-disable').trigger('click')
  expect(ui.popover).toBeNull()
  expect(settings.checkUpdatesOnStartup).toBe(false)
  expect(notice.find('.update-anchor').exists()).toBe(false)
  settings.checkUpdatesOnStartup = true
  await flushPromises()
  expect(commands.checkAppUpdate).toHaveBeenCalledTimes(2)
  expect(notice.find('.update-trigger').exists()).toBe(true)
})
