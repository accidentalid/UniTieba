/* ==========================================================================
   UI store — popovers, modal, context menu, toasts, loading, hover preview
   ========================================================================== */
import { t } from '../lib/i18n.ts'
import { reactive } from 'vue'

export type PopoverName = 'tabs' | 'notifications' | 'split' | 'search' | 'update'

/** 与 ModalHost.vue 的 META 表保持一致 */
export type ModalType =
  | 'login'
  | 'miniCaptcha'
  | 'account'
  | 'barInfo'
  | 'subReply'
  | 'hotkeys'
  | 'lightbox'
  | 'newThread'
  | 'userList'
  | 'blackUser'
  | 'update'

export type CtxKind = 'thread' | 'forum' | 'tab' | 'page' | 'image' | 'threadPage' | 'selection'

export interface ModalState {
  type: ModalType
  [key: string]: unknown
}

export interface CtxMenuState {
  kind: CtxKind
  x: number
  y: number
  triggerTop?: number
  data: Record<string, unknown>
}

export interface ToastItem {
  id: number
  text: string
  icon: string
}

export interface ToastOptions {
  icon?: string
  duration?: number
}

export interface HoverPreviewState {
  src: string
  x: number
  y: number
}

export interface UiState {
  popover: PopoverName | null
  modal: ModalState | null
  coveredModal: ModalState | null
  ctx: CtxMenuState | null
  toasts: ToastItem[]
  loading: boolean
  loadingText: string
  refreshing: boolean
  hoverPreview: HoverPreviewState | null
  searchFocus: number
  appWidth: number
}

let seq = 1

export const ui = reactive<UiState>({
  popover: null,
  modal: null,
  coveredModal: null,
  ctx: null, // { kind, x, y, data }
  toasts: [],
  loading: false,
  loadingText: '',
  refreshing: false, // titlebar refresh spinner
  hoverPreview: null, // { src, x, y }
  searchFocus: 0, // bump to focus the open search dialog (Ctrl+K)
  appWidth: typeof window !== 'undefined' ? window.innerWidth : 1280 // live width of the app frame (ResizeObserver in App.vue)
})

export function togglePopover(name: PopoverName): void {
  ui.popover = ui.popover === name ? null : name
}

export function closePopover(): void {
  ui.popover = null
}

export function openModal(type: ModalType, props: Record<string, unknown> = {}): void {
  ui.coveredModal = type === 'lightbox' ? (ui.modal?.type === 'lightbox' ? ui.coveredModal : ui.modal) : null
  ui.hoverPreview = null
  ui.modal = { type, ...props }
}

export function closeModal(): void {
  ui.modal = ui.coveredModal
  ui.coveredModal = null
}

/** Esc 每次只退出最上层，完整清理仍由 closeOverlays 负责。 */
export function dismissTop(): boolean {
  if (ui.ctx) closeCtx()
  else if (ui.modal) closeModal()
  else if (ui.popover) closePopover()
  else return false
  return true
}

export function openCtx(kind: CtxKind, event: MouseEvent, data: Record<string, unknown> = {}): void {
  event.preventDefault()
  event.stopPropagation()
  // “更多”菜单避开整颗按钮，右键菜单以鼠标位置为准。
  const button =
    event.type === 'click' && event.currentTarget instanceof HTMLButtonElement
      ? event.currentTarget.getBoundingClientRect()
      : null
  ui.ctx = button
    ? { kind, x: button.left + button.width / 2, y: button.bottom, triggerTop: button.top, data }
    : { kind, x: event.clientX, y: event.clientY, data }
  ui.popover = null
}

export function closeCtx(): void {
  ui.ctx = null
}

export function closeOverlays(): boolean {
  let closed = false
  if (ui.ctx) {
    ui.ctx = null
    closed = true
  }
  if (ui.popover) {
    ui.popover = null
    closed = true
  }
  if (ui.modal) {
    ui.modal = null
    ui.coveredModal = null
    closed = true
  }
  return closed
}

export function toast(text: string, { icon = 'checkCircle', duration = 2400 }: ToastOptions = {}): void {
  const id = seq++
  ui.toasts.push({ id, text, icon })
  setTimeout(() => {
    const i = ui.toasts.findIndex((t) => t.id === id)
    if (i >= 0) ui.toasts.splice(i, 1)
  }, duration)
}

let loadingTimer: ReturnType<typeof setTimeout> | undefined
export function showLoading(text = t('加载中…', 'Loading…')): void {
  clearTimeout(loadingTimer)
  loadingTimer = setTimeout(() => {
    ui.loading = true
    ui.loadingText = text
  }, 180)
}

export function hideLoading(): void {
  clearTimeout(loadingTimer)
  ui.loading = false
}

export function flashRefresh(): void {
  ui.refreshing = true
  setTimeout(() => {
    ui.refreshing = false
  }, 520)
}

export function focusSearch(): void {
  if (ui.modal) return
  closeCtx()
  if (ui.popover !== 'search') ui.popover = 'search'
  ui.searchFocus++
}
