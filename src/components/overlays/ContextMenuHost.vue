<script setup lang="ts">
import { t } from '../../lib/i18n.ts'
import { canUseMini, miniSupported, openMini, routeForMini } from '../../mini/host.ts'
import { computed, ref, watch } from 'vue'
import { useSaveImage } from '../../composables/useSaveImage.ts'
import { menuPlacement } from '../../lib/menuPlacement.ts'
import Icon from '../ui/Icon.vue'
import { ui, closeCtx, toast, openModal } from '../../stores/ui'
import {
  ws,
  activeRoute,
  current,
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
    toast(
      on
        ? t(`已关注 ${forum.name}`, `Following ${forum.name}`)
        : t(`已取消关注 ${forum.name}`, `Unfollowed ${forum.name}`),
      { icon: on ? 'checkCircle' : 'info' }
    )
  } catch (err) {
    toast(errorMessage(err), { icon: 'info' })
  }
}

async function sign(fid: number) {
  const forum = forumOf(fid)
  if (!forum) return
  try {
    await signOne(fid, forum.name)
    toast(t(`${forum.name} 签到成功`, `Checked in to ${forum.name}`), { icon: 'signIn' })
  } catch (err) {
    toast(errorMessage(err), { icon: 'info' })
  }
}

async function copyLink(tid: number) {
  const ok = await copyText(threadUrl(tid))
  toast(ok ? t('链接已复制', 'Link copied') : t('复制失败', 'Copy failed'), { icon: ok ? 'copy' : 'info' })
}

async function copyString(text: string, okText: string) {
  const ok = await copyText(text)
  toast(ok ? okText : t('复制失败', 'Copy failed'), { icon: ok ? 'copy' : 'info' })
}

const { saving, saveImage } = useSaveImage()
async function copyImg(src: string) {
  try {
    await copyImage(src)
    toast(t('已复制图片', 'Image copied'), { icon: 'image' })
  } catch (err) {
    toast(errorMessage(err), { icon: 'info' })
  }
}

const items = computed<(CtxItem | { sep: boolean })[]>(() => {
  const c = ui.ctx
  if (!c) return []
  const { kind, data } = c
  const out: (CtxItem | { sep: boolean })[] = []
  const miniItem = (on: () => unknown): CtxItem => ({
    label: t('在迷你窗打开', 'Open in mini window'),
    icon: 'newWindow',
    on
  })
  const selected = typeof data.selected === 'string' ? data.selected.trim() : ''
  if (kind === 'thread') {
    const tid = ctxId(data.id)
    if (!tid) return out
    if (selected) {
      out.push({
        label: t('复制选中文字', 'Copy selection'),
        icon: 'copy',
        hint: 'Ctrl C',
        on: () => copyString(selected, t('已复制文字', 'Text copied'))
      })
      out.push(SEP)
    }
    out.push({ label: t('打开', 'Open'), icon: 'comment', on: () => openThread(tid) })
    out.push({
      label: t('在另一侧窗格打开', 'Open in other pane'),
      icon: 'sideOpen',
      hint: t('Shift 点击', 'Shift+click'),
      on: () => openSide({ view: 'thread', threadId: tid })
    })
    out.push({
      label: t('在新标签页打开', 'Open in new tab'),
      icon: 'newTab',
      hint: t('Ctrl 点击', 'Ctrl+click'),
      on: () => openThread(tid, { ctrl: true })
    })
    if (miniSupported)
      out.push(
        miniItem(() =>
          openMini({ kind: 'thread', tid, title: typeof data.title === 'string' ? data.title : undefined })
        )
      )
    out.push(SEP)
    out.push({ label: t('复制链接', 'Copy link'), icon: 'link', on: () => copyLink(tid) })
  } else if (kind === 'image') {
    const src = typeof data.src === 'string' ? data.src : ''
    if (!src) return out
    if (selected) {
      out.push({
        label: t('复制选中文字', 'Copy selection'),
        icon: 'copy',
        hint: 'Ctrl C',
        on: () => copyString(selected, t('已复制文字', 'Text copied'))
      })
      out.push(SEP)
    }
    out.push({ label: t('复制图片', 'Copy image'), icon: 'image', on: () => copyImg(src) })
    out.push({
      label: t('保存图片…', 'Save image…'),
      icon: 'download',
      disabled: saving.value,
      on: () => saveImage(src)
    })
    out.push({
      label: t('复制图片链接', 'Copy image link'),
      icon: 'link',
      on: () => copyString(src, t('已复制图片链接', 'Image link copied'))
    })
    out.push({ label: t('在浏览器打开原图', 'Open original in browser'), icon: 'popOut', on: () => openExternal(src) })
    if (!data.inLightbox) {
      const list = Array.isArray(data.images)
        ? data.images.filter((x): x is string => typeof x === 'string' && x.length > 0)
        : [src]
      const idx = typeof data.index === 'number' ? data.index : 0
      out.push(SEP)
      out.push({
        label: t('查看大图', 'View full size'),
        icon: 'zoomIn',
        on: () => openModal('lightbox', { images: list, index: idx, gallery: data.gallery })
      })
    }
  } else if (kind === 'threadPage') {
    const pane: Pane = data.pane === 'right' ? 'right' : 'left'
    const tid = ctxId(data.threadId)
    const blockText = typeof data.blockText === 'string' ? data.blockText.trim() : ''
    if (selected) {
      out.push({
        label: t('复制', 'Copy'),
        icon: 'copy',
        hint: 'Ctrl C',
        on: () => copyString(selected, t('已复制文字', 'Text copied'))
      })
      out.push(SEP)
    } else if (blockText) {
      out.push({
        label: t('复制本段文字', 'Copy paragraph'),
        icon: 'copy',
        on: () => copyString(blockText, t('已复制文字', 'Text copied'))
      })
      out.push(SEP)
    }
    const markdown = data.markdown
    if (typeof markdown === 'string' && markdown)
      out.push({
        label: t('复制本楼为 Markdown', 'Copy as Markdown'),
        icon: 'copy',
        on: () => copyString(markdown, t('已复制 Markdown', 'Markdown copied'))
      })
    if (miniSupported && tid) out.push(miniItem(() => openMini(routeForMini(activeRoute(pane), pane))))
    if (tid) out.push({ label: t('复制帖子链接', 'Copy thread link'), icon: 'link', on: () => copyLink(tid) })
    out.push({ label: t('刷新', 'Refresh'), icon: 'refresh', hint: 'Ctrl R', on: () => reload(pane) })
    out.push({ label: t('回到顶部', 'Back to top'), icon: 'arrowUp', on: () => scrollPaneToTop(pane) })
  } else if (kind === 'selection') {
    if (selected) {
      out.push({
        label: t('复制', 'Copy'),
        icon: 'copy',
        hint: 'Ctrl C',
        on: () => copyString(selected, t('已复制文字', 'Text copied'))
      })
    }
  } else if (kind === 'forum') {
    const fid = ctxId(data.id)
    const forum = forumOf(fid)
    if (!fid || !forum) return out
    const followed = isFollowed(fid)
    out.push({
      label: t('打开贴吧', 'Open forum'),
      icon: 'navForums',
      on: () => navigate({ view: 'bar', forumId: fid })
    })
    out.push({
      label: t('在新标签页打开', 'Open in new tab'),
      icon: 'newTab',
      on: () => createTab(ws.focused, { view: 'bar', forumId: fid })
    })
    if (miniSupported) out.push(miniItem(() => openMini({ kind: 'forum', name: forum.name })))
    out.push(SEP)
    out.push({
      label: followed ? t('取消关注', 'Unfollow') : t('关注贴吧', 'Follow forum'),
      icon: followed ? 'checkCircle' : 'plus',
      on: () => toggleFollow(fid)
    })
    if (followed && !isSigned(fid)) {
      out.push({ label: t('签到', 'Check in'), icon: 'signIn', disabled: isSigning(fid), on: () => sign(fid) })
    }
    out.push({
      label: t('查看吧信息', 'About this forum'),
      icon: 'info',
      on: () => openModal('barInfo', { forumId: fid })
    })
    if (data.from === 'nav') {
      out.push(SEP)
      out.push({ label: t('从侧栏移除', 'Remove from sidebar'), icon: 'delete', on: () => removeRecentForum(fid) })
    }
  } else if (kind === 'tab') {
    const tab = ws.tabs.find((x) => x.id === data.id)
    if (!tab) return out
    const target = tab.pane === 'left' ? 'right' : 'left'
    out.push({ label: t('重新加载', 'Reload'), icon: 'refresh', hint: 'Ctrl R', on: () => void (tab.reload++, true) })
    out.push({ label: t('复制标签页', 'Duplicate tab'), icon: 'copy', on: () => duplicateTab(tab.id) })
    if (canUseMini(current(tab))) out.push(miniItem(() => openMini(routeForMini(current(tab), tab.pane))))
    out.push({
      label: tab.pane === 'left' ? t('移到右侧窗格', 'Move to right pane') : t('移到左侧窗格', 'Move to left pane'),
      icon: tab.pane === 'left' ? 'sideOpen' : 'panelLeft',
      on: () => moveTab(tab.id, target, -1, { activate: true })
    })
    out.push(SEP)
    out.push({ label: t('关闭标签页', 'Close tab'), icon: 'close', hint: 'Ctrl W', on: () => closeTab(tab.id) })
    out.push({
      label: t('关闭同侧其他标签页', 'Close other tabs in pane'),
      icon: 'closeSm',
      on: () => closeOthers(tab.id)
    })
  } else if (kind === 'page') {
    const pane: Pane = data.pane === 'right' ? 'right' : 'left'
    if (selected) {
      out.push({
        label: t('复制选中文字', 'Copy selection'),
        icon: 'copy',
        hint: 'Ctrl C',
        on: () => copyString(selected, t('已复制文字', 'Text copied'))
      })
      out.push(SEP)
    }
    out.push({ label: t('刷新', 'Refresh'), icon: 'refresh', hint: 'Ctrl R', on: () => reload(pane) })
    out.push({ label: t('回到顶部', 'Back to top'), icon: 'arrowUp', on: () => scrollPaneToTop(pane) })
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
