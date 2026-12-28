<script setup lang="ts">
import { t } from '../../lib/i18n.ts'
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
  <nav class="rail" :aria-label="t('主导航', 'Main navigation')">
    <button
      class="rail-item"
      :class="{ active: view === 'home' }"
      type="button"
      :data-tip="t('首页', 'Home')"
      @click="navTo('home')"
    >
      <span class="rail-ico"><Icon :name="view === 'home' ? 'navHomeActive' : 'navHome'" :size="22" /></span>
      <span class="rail-label">{{ t('首页', 'Home') }}</span>
    </button>
    <button
      class="rail-item"
      :class="{ active: view === 'forums' }"
      type="button"
      :data-tip="t('贴吧', 'Forums')"
      @click="navTo('forums')"
    >
      <span class="rail-ico"><Icon :name="view === 'forums' ? 'navForumsActive' : 'navForums'" :size="22" /></span>
      <span class="rail-label">{{ t('贴吧', 'Forums') }}</span>
    </button>
    <button
      class="rail-item"
      :class="{ active: view === 'reading' }"
      type="button"
      :data-tip="t('阅读中心', 'Reading')"
      @click="navTo('reading')"
    >
      <span class="rail-ico"><Icon :name="view === 'reading' ? 'bookFilled' : 'book'" :size="22" /></span>
      <span class="rail-label">{{ t('阅读中心', 'Reading') }}</span>
    </button>
    <button
      class="rail-item"
      :class="{ active: ui.popover === 'notifications' }"
      type="button"
      :data-tip="t('消息', 'Messages')"
      :aria-expanded="ui.popover === 'notifications'"
      data-popover-root
      @click="messages"
    >
      <span class="rail-ico"><Icon name="bell" :size="22" /></span>
      <span class="rail-label">{{ t('消息', 'Messages') }}</span>
    </button>
    <button
      class="rail-item"
      :class="{ active: view === 'profile' }"
      type="button"
      :data-tip="t('我的', 'Profile')"
      @click="navTo('profile')"
    >
      <span class="rail-ico"><Icon :name="view === 'profile' ? 'navProfileActive' : 'navProfile'" :size="22" /></span>
      <span class="rail-label">{{ t('我的', 'Profile') }}</span>
    </button>

    <div v-if="bars.length" class="recent-list">
      <div class="rail-cap">{{ t('最近逛过', 'Recent forums') }}</div>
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
    <button
      class="rail-item"
      type="button"
      :data-tip="t('快捷键 (?)', 'Keyboard shortcuts (?)')"
      @click="openModal('hotkeys')"
    >
      <span class="rail-ico"><Icon name="keyboard" :size="20" /></span>
      <span class="rail-label">{{ t('快捷键', 'Shortcuts') }}</span>
    </button>
    <button
      class="rail-item"
      :class="{ active: view === 'settings' }"
      type="button"
      :data-tip="t('设置', 'Settings')"
      @click="navTo('settings')"
    >
      <span class="rail-ico"
        ><Icon :name="view === 'settings' ? 'navSettingsActive' : 'navSettings'" :size="22"
      /></span>
      <span class="rail-label">{{ t('设置', 'Settings') }}</span>
    </button>
  </nav>
  <KeepAlive v-if="session.user" :key="session.epoch">
    <NotificationsPopover v-if="ui.popover === 'notifications'" />
  </KeepAlive>
</template>
