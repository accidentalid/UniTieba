<script setup>
import { ref, computed, watch, nextTick } from 'vue'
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
  createTab
} from '../../stores/workspace.js'
import {
  toggleFavorite,
  toggleArchive,
  thread,
  forum,
  forumState,
  followForum,
  signForum,
  removeRecentForum,
  content
} from '../../stores/content.js'

const el = ref(null)
const pos = ref({ x: 0, y: 0 })

watch(
  () => ui.ctx,
  async (c) => {
    if (!c) return
    pos.value = { x: c.x, y: c.y }
    await nextTick()
    const r = el.value && el.value.getBoundingClientRect()
    if (r) {
      pos.value = {
        x: Math.max(8, Math.min(c.x, window.innerWidth - r.width - 8)),
        y: Math.max(8, Math.min(c.y, window.innerHeight - r.height - 8))
      }
    }
  },
  { flush: 'post' }
)

const SEP = { sep: true }

const items = computed(() => {
  const c = ui.ctx
  if (!c) return []
  const { kind, data } = c
  const out = []
  if (kind === 'thread') {
    const t = thread(data.id)
    if (!t) return out
    const fav = !!content.threads[t.id].favoriteAt
    const arc = !!content.threads[t.id].archivedAt
    out.push({ label: '打开', icon: 'comment', on: () => openThread(t.id) })
    out.push({
      label: '在另一侧窗格打开',
      icon: 'sideOpen',
      hint: 'Shift 点击',
      on: () => openSide({ view: 'thread', threadId: t.id })
    })
    out.push({ label: '在新标签页打开', icon: 'newTab', hint: 'Ctrl 点击', on: () => openThread(t.id, { ctrl: true }) })
    out.push(SEP)
    out.push({
      label: fav ? '取消收藏' : '收藏帖子',
      icon: fav ? 'favoriteFilled' : 'favorite',
      on: () => toggleFavorite(t.id)
    })
    out.push({ label: arc ? '删除离线归档' : '离线归档', icon: 'archive', on: () => toggleArchive(t.id) })
    out.push({ label: '加入集锦…', icon: 'collections', on: () => openModal('collections', { threadId: t.id }) })
    out.push({ label: '分享…', icon: 'share', on: () => openModal('share', { threadId: t.id }) })
    out.push(SEP)
    out.push({ label: '复制链接', icon: 'link', on: () => toast('链接已复制', { icon: 'copy' }) })
    out.push({
      label: '举报',
      icon: 'flag',
      danger: true,
      on: () => toast('已收到举报，我们会尽快处理', { icon: 'flag' })
    })
  } else if (kind === 'forum') {
    const f = forum(data.id)
    if (!f) return out
    const st = forumState(f.id)
    out.push({ label: '打开贴吧', icon: 'navForums', on: () => navigate({ view: 'bar', forumId: f.id }) })
    out.push({
      label: '在新标签页打开',
      icon: 'newTab',
      on: () => createTab(ws.focused, { view: 'bar', forumId: f.id })
    })
    out.push(SEP)
    out.push({
      label: st.followed ? '取消关注' : '关注贴吧',
      icon: st.followed ? 'checkCircle' : 'plus',
      on: () => followForum(f.id, !st.followed)
    })
    if (!st.signed) out.push({ label: '签到', icon: 'signIn', on: () => signForum(f.id) })
    out.push({ label: '查看吧信息与吧规', icon: 'info', on: () => openModal('barInfo', { forumId: f.id }) })
    if (data.from === 'nav') {
      out.push(SEP)
      out.push({ label: '从侧栏移除', icon: 'delete', on: () => removeRecentForum(f.id) })
    }
  } else if (kind === 'tab') {
    const t = ws.tabs.find((x) => x.id === data.id)
    if (!t) return out
    const target = t.pane === 'left' ? 'right' : 'left'
    out.push({ label: '重新加载', icon: 'refresh', hint: 'Ctrl R', on: () => (t.reload++, true) })
    out.push({ label: '复制标签页', icon: 'copy', on: () => duplicateTab(t.id) })
    out.push({
      label: t.pane === 'left' ? '移到右侧窗格' : '移到左侧窗格',
      icon: t.pane === 'left' ? 'sideOpen' : 'panelLeft',
      on: () => moveTab(t.id, target, -1, { activate: true })
    })
    out.push(SEP)
    out.push({ label: '关闭标签页', icon: 'close', hint: 'Ctrl W', on: () => closeTab(t.id) })
    out.push({ label: '关闭同侧其他标签页', icon: 'closeSm', on: () => closeOthers(t.id) })
  }
  return out
})

function click(it) {
  closeCtx()
  it.on && it.on()
}
</script>

<template>
  <Teleport to="body">
    <Transition name="ctx">
      <div v-if="ui.ctx && items.length" ref="el" class="ctx-menu" :style="{ left: pos.x + 'px', top: pos.y + 'px' }">
        <template v-for="(it, i) in items" :key="i">
          <div v-if="it.sep" class="ctx-sep" />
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
