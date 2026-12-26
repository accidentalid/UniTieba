<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useSaveImage } from '../../composables/useSaveImage.ts'
import { menuPlacement } from '../../lib/menuPlacement.ts'
import Icon from '../ui/Icon.vue'
import { ui, closeCtx, toast, openModal } from '../../stores/ui'
import {
  ws,
  openThread,
  openSide,
  navigate,
  duplicateTab,
  moveTab,
  closeTab,
  closeOthers,
  createTab,
  reload,
  scrollPaneToTop,
  type Pane
} from '../../stores/workspace.ts'
import { forumOf, isFollowed, isSigned, isSigning, removeRecentForum, setFollowed, signOne } from '../../stores/library'
import { errorMessage } from '../../lib/api'
import { copyImage, copyText, openExternal, threadUrl } from '../../lib/external'

interface CtxItem {
  label: string
  icon: string
  hint?: string
  danger?: boolean
  disabled?: boolean
  on: () => unknown
}

const SEP = { sep: true }

const menu = ref<HTMLElement | null>(null)
const position = ref<ReturnType<typeof menuPlacement>>()

// 动画起始时 getBoundingClientRect 会缩小 4%，这里使用真实布局宽高。
watch(
  [() => ui.ctx, menu],
  ([anchor, node], _, onCleanup) => {
    if (!anchor || !node) return
    const update = () => {
      position.value = menuPlacement(anchor, node, window)
    }
    update()
    const observer = new ResizeObserver(update)
    observer.observe(node)
    window.addEventListener('resize', update)
    onCleanup(() => {
      observer.disconnect()
      window.removeEventListener('resize', update)
    })
  },
  { flush: 'post' }
)

// data-ctx 元素上的 data-id 经 dataset 读出来是字符串，id 一律是数字
const ctxId = (value: unknown): number => Number(value)

async function toggleFollow(fid: number) {
  const forum = forumOf(fid)
  if (!forum) return
  const on = !isFollowed(fid)
  try {
    await setFollowed(forum, on)
    toast(on ? `已关注 ${forum.name}` : `已取消关注 ${forum.name}`, { icon: on ? 'checkCircle' : 'info' })
  } catch (err) {
    toast(errorMessage(err), { icon: 'info' })
  }
}

async function sign(fid: number) {
  const forum = forumOf(fid)
  if (!forum) return
  try {
    await signOne(fid, forum.name)
    toast(`${forum.name} 签到成功`, { icon: 'signIn' })
  } catch (err) {
    toast(errorMessage(err), { icon: 'info' })
  }
}

async function copyLink(tid: number) {
  const ok = await copyText(threadUrl(tid))
  toast(ok ? '链接已复制' : '复制失败', { icon: ok ? 'copy' : 'info' })
}

async function copyString(text: string, okText: string) {
  const ok = await copyText(text)
  toast(ok ? okText : '复制失败', { icon: ok ? 'copy' : 'info' })
}

const { saving, saveImage } = useSaveImage()
async function copyImg(src: string) {
  try {
    await copyImage(src)
    toast('已复制图片', { icon: 'image' })
  } catch (err) {
    toast(errorMessage(err), { icon: 'info' })
  }
}

const items = computed<(CtxItem | { sep: boolean })[]>(() => {
  const c = ui.ctx
  if (!c) return []
  const { kind, data } = c
  const out: (CtxItem | { sep: boolean })[] = []
  const selected = typeof data.selected === 'string' ? data.selected.trim() : ''
  if (kind === 'thread') {
    const tid = ctxId(data.id)
    if (!tid) return out
    if (selected) {
      out.push({ label: '复制选中文字', icon: 'copy', hint: 'Ctrl C', on: () => copyString(selected, '已复制文字') })
      out.push(SEP)
    }
    out.push({ label: '打开', icon: 'comment', on: () => openThread(tid) })
    out.push({
      label: '在另一侧窗格打开',
      icon: 'sideOpen',
      hint: 'Shift 点击',
      on: () => openSide({ view: 'thread', threadId: tid })
    })
    out.push({
      label: '在新标签页打开',
      icon: 'newTab',
      hint: 'Ctrl 点击',
      on: () => openThread(tid, { ctrl: true })
    })
    out.push(SEP)
    out.push({ label: '复制链接', icon: 'link', on: () => copyLink(tid) })
  } else if (kind === 'image') {
    const src = typeof data.src === 'string' ? data.src : ''
    if (!src) return out
    if (selected) {
      out.push({ label: '复制选中文字', icon: 'copy', hint: 'Ctrl C', on: () => copyString(selected, '已复制文字') })
      out.push(SEP)
    }
    out.push({ label: '复制图片', icon: 'image', on: () => copyImg(src) })
    out.push({ label: '保存图片…', icon: 'download', disabled: saving.value, on: () => saveImage(src) })
    out.push({ label: '复制图片链接', icon: 'link', on: () => copyString(src, '已复制图片链接') })
    out.push({ label: '在浏览器打开原图', icon: 'popOut', on: () => openExternal(src) })
    if (!data.inLightbox) {
      const list = Array.isArray(data.images)
        ? data.images.filter((x): x is string => typeof x === 'string' && x.length > 0)
        : [src]
      const idx = typeof data.index === 'number' ? data.index : 0
      out.push(SEP)
      out.push({
        label: '查看大图',
        icon: 'zoomIn',
        on: () => openModal('lightbox', { images: list, index: idx, gallery: data.gallery })
      })
    }
  } else if (kind === 'threadPage') {
    const pane: Pane = data.pane === 'right' ? 'right' : 'left'
    const tid = ctxId(data.threadId)
    const blockText = typeof data.blockText === 'string' ? data.blockText.trim() : ''
    if (selected) {
      out.push({ label: '复制', icon: 'copy', hint: 'Ctrl C', on: () => copyString(selected, '已复制文字') })
      out.push(SEP)
    } else if (blockText) {
      out.push({ label: '复制本段文字', icon: 'copy', on: () => copyString(blockText, '已复制文字') })
      out.push(SEP)
    }
    const markdown = data.markdown
    if (typeof markdown === 'string' && markdown)
      out.push({ label: '复制本楼为 Markdown', icon: 'copy', on: () => copyString(markdown, '已复制 Markdown') })
    if (tid) out.push({ label: '复制帖子链接', icon: 'link', on: () => copyLink(tid) })
    out.push({ label: '刷新', icon: 'refresh', hint: 'Ctrl R', on: () => reload(pane) })
    out.push({ label: '回到顶部', icon: 'arrowUp', on: () => scrollPaneToTop(pane) })
  } else if (kind === 'selection') {
    if (selected) {
      out.push({ label: '复制', icon: 'copy', hint: 'Ctrl C', on: () => copyString(selected, '已复制文字') })
    }
  } else if (kind === 'forum') {
    const fid = ctxId(data.id)
    const forum = forumOf(fid)
    if (!fid || !forum) return out
    const followed = isFollowed(fid)
    out.push({ label: '打开贴吧', icon: 'navForums', on: () => navigate({ view: 'bar', forumId: fid }) })
    out.push({
      label: '在新标签页打开',
      icon: 'newTab',
      on: () => createTab(ws.focused, { view: 'bar', forumId: fid })
    })
    out.push(SEP)
    out.push({
      label: followed ? '取消关注' : '关注贴吧',
      icon: followed ? 'checkCircle' : 'plus',
      on: () => toggleFollow(fid)
    })
    if (followed && !isSigned(fid)) {
      out.push({ label: '签到', icon: 'signIn', disabled: isSigning(fid), on: () => sign(fid) })
    }
    out.push({ label: '查看吧信息', icon: 'info', on: () => openModal('barInfo', { forumId: fid }) })
    if (data.from === 'nav') {
      out.push(SEP)
      out.push({ label: '从侧栏移除', icon: 'delete', on: () => removeRecentForum(fid) })
    }
  } else if (kind === 'tab') {
    const t = ws.tabs.find((x) => x.id === data.id)
    if (!t) return out
    const target = t.pane === 'left' ? 'right' : 'left'
    out.push({ label: '重新加载', icon: 'refresh', hint: 'Ctrl R', on: () => void (t.reload++, true) })
    out.push({ label: '复制标签页', icon: 'copy', on: () => duplicateTab(t.id) })
    out.push({
      label: t.pane === 'left' ? '移到右侧窗格' : '移到左侧窗格',
      icon: t.pane === 'left' ? 'sideOpen' : 'panelLeft',
      on: () => moveTab(t.id, target, -1, { activate: true })
    })
    out.push(SEP)
    out.push({ label: '关闭标签页', icon: 'close', hint: 'Ctrl W', on: () => closeTab(t.id) })
    out.push({ label: '关闭同侧其他标签页', icon: 'closeSm', on: () => closeOthers(t.id) })
  } else if (kind === 'page') {
    const pane: Pane = data.pane === 'right' ? 'right' : 'left'
    if (selected) {
      out.push({ label: '复制选中文字', icon: 'copy', hint: 'Ctrl C', on: () => copyString(selected, '已复制文字') })
      out.push(SEP)
    }
    out.push({ label: '刷新', icon: 'refresh', hint: 'Ctrl R', on: () => reload(pane) })
    out.push({ label: '回到顶部', icon: 'arrowUp', on: () => scrollPaneToTop(pane) })
  }
  return out
})

function click(it: CtxItem) {
  closeCtx()
  void it.on()
}
</script>

<template>
  <Teleport to="body">
    <Transition name="ctx">
      <div v-if="ui.ctx && items.length" ref="menu" class="ctx-menu" :style="position">
        <template v-for="(it, i) in items" :key="i">
          <div v-if="'sep' in it" class="ctx-sep" />
          <button
            v-else
            class="ctx-item"
            :class="{ danger: it.danger }"
            type="button"
            :disabled="it.disabled"
            @click="click(it)"
          >
            <Icon :name="it.icon" :size="16" />
            <span class="grow">{{ it.label }}</span>
            <span v-if="it.hint" class="kbd">{{ it.hint }}</span>
          </button>
        </template>
      </div>
    </Transition>
  </Teleport>
</template>
