<script setup lang="ts">
import { computed } from 'vue'
import Icon from '../ui/Icon.vue'
import { focusedTab, current, focusedView, navTo, openBar } from '../../stores/workspace.ts'
import { recentForums, threadForumOf } from '../../stores/library'
import { openModal, togglePopover, ui } from '../../stores/ui.ts'
import { session } from '../../stores/session.ts'
import NotificationsPopover from '../overlays/NotificationsPopover.vue'
import UpdateNotice from './UpdateNotice.vue'

const view = computed(() => focusedView())

/* Quick access = recently visited bars (max 5, right-click → 从侧栏移除).
   The collapsed rail only has room for their avatars; the expanded one lists them with names. */
const RECENT_MAX = 5
const bars = computed(() => recentForums.value.slice(0, RECENT_MAX))

/* The bar shown in the focused tab (a bar page or one of its threads). */
const activeForum = computed(() => {
  const r = current(focusedTab.value)
  if (!r) return null
  if (r.view === 'bar') return r.forumId ?? null
  if (r.view === 'thread' && r.threadId !== undefined) return threadForumOf(r.threadId) ?? null
  return null
})

function messages() {
  if (session.user) togglePopover('notifications')
  else openModal('login')
}

function goBar(id: number) {
  openBar(id)
}
</script>

<template>
  <nav class="rail" aria-label="主导航">
    <button class="rail-item" :class="{ active: view === 'home' }" type="button" data-tip="首页" @click="navTo('home')">
      <span class="rail-ico"><Icon :name="view === 'home' ? 'navHomeActive' : 'navHome'" :size="22" /></span>
      <span class="rail-label">首页</span>
    </button>
    <button
      class="rail-item"
      :class="{ active: view === 'forums' }"
      type="button"
      data-tip="贴吧"
      @click="navTo('forums')"
    >
      <span class="rail-ico"><Icon :name="view === 'forums' ? 'navForumsActive' : 'navForums'" :size="22" /></span>
      <span class="rail-label">贴吧</span>
    </button>
    <button
      class="rail-item"
      :class="{ active: view === 'reading' }"
      type="button"
      data-tip="阅读中心"
      @click="navTo('reading')"
    >
      <span class="rail-ico"><Icon :name="view === 'reading' ? 'bookFilled' : 'book'" :size="22" /></span>
      <span class="rail-label">阅读中心</span>
    </button>
    <button
      class="rail-item"
      :class="{ active: ui.popover === 'notifications' }"
      type="button"
      data-tip="消息"
      :aria-expanded="ui.popover === 'notifications'"
      data-popover-root
      @click="messages"
    >
      <span class="rail-ico"><Icon name="bell" :size="22" /></span>
      <span class="rail-label">消息</span>
    </button>
    <button
      class="rail-item"
      :class="{ active: view === 'profile' }"
      type="button"
      data-tip="我的"
      @click="navTo('profile')"
    >
      <span class="rail-ico"><Icon :name="view === 'profile' ? 'navProfileActive' : 'navProfile'" :size="22" /></span>
      <span class="rail-label">我的</span>
    </button>

    <div v-if="bars.length" class="recent-list">
      <div class="rail-cap">最近逛过</div>
      <div class="rail-sep" />
      <button
        v-for="f in bars"
        :key="f.id"
        class="rail-item rail-row"
        :class="{ active: activeForum === f.id }"
        type="button"
        :data-tip="f.name"
        data-ctx="forum"
        :data-id="f.id"
        data-ctx-from="nav"
        @click="goBar(f.id)"
      >
        <img class="avatar" :src="f.avatar" alt="" draggable="false" />
        <span class="rail-label">{{ f.name }}</span>
      </button>
    </div>

    <div class="rail-spacer" />
    <UpdateNotice />
    <button class="rail-item" type="button" data-tip="快捷键 (?)" @click="openModal('hotkeys')">
      <span class="rail-ico"><Icon name="keyboard" :size="20" /></span>
      <span class="rail-label">快捷键</span>
    </button>
    <button
      class="rail-item"
      :class="{ active: view === 'settings' }"
      type="button"
      data-tip="设置"
      @click="navTo('settings')"
    >
      <span class="rail-ico"
        ><Icon :name="view === 'settings' ? 'navSettingsActive' : 'navSettings'" :size="22"
      /></span>
      <span class="rail-label">设置</span>
    </button>
  </nav>
  <KeepAlive v-if="session.user" :key="session.epoch">
    <NotificationsPopover v-if="ui.popover === 'notifications'" />
  </KeepAlive>
</template>
