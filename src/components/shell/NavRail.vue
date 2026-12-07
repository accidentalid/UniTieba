<script setup>
import { computed } from 'vue'
import Icon from '../ui/Icon.vue'
import { focusedTab, current, focusedView, navTo, openThread, openBar } from '../../stores/workspace.js'
import { settings } from '../../stores/settings.js'
import { content, thread, recentForums, touchForum } from '../../stores/content.js'
import { openModal } from '../../stores/ui'

const view = computed(() => focusedView())

/* Quick access = recently visited bars (max 5, right-click → 从侧栏移除).
   The collapsed rail only has room for their avatars; the expanded one lists
   them with names, followed by the collections. */
const RECENT_MAX = 5
const bars = computed(() => recentForums.value.slice(0, RECENT_MAX))
const collections = computed(() => content.collections.filter((c) => c.threadId && c.avatar))
const showCols = computed(() => settings.showNavCollections && collections.value.length > 0)

/* The bar shown in the focused tab (a bar page or one of its threads). */
const activeForum = computed(() => {
  const r = current(focusedTab.value)
  if (!r) return null
  if (r.view === 'bar') return r.forumId
  if (r.view === 'thread') return thread(r.threadId)?.forumId || null
  return null
})

function goBar(id) {
  touchForum(id) // most recent first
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
      :class="{ active: view === 'profile' }"
      type="button"
      data-tip="我的"
      @click="navTo('profile')"
    >
      <span class="rail-ico"><Icon :name="view === 'profile' ? 'navProfileActive' : 'navProfile'" :size="22" /></span>
      <span class="rail-label">我的</span>
    </button>

    <div v-if="bars.length" class="rail-cap">最近逛过</div>
    <div v-if="bars.length" class="rail-sep" />
    <button
      v-for="f in bars"
      :key="f.id"
      class="rail-item rail-row"
      :class="{ active: activeForum === f.id }"
      type="button"
      :data-tip="f.displayName"
      data-ctx="forum"
      :data-id="f.id"
      data-ctx-from="nav"
      @click="goBar(f.id)"
    >
      <img class="avatar" :src="f.avatar" alt="" />
      <span class="rail-label">{{ f.displayName }}</span>
    </button>

    <div v-if="showCols" class="rail-cap rail-only-open">集锦</div>
    <button
      v-for="c in collections"
      :key="c.id"
      class="rail-item rail-row rail-only-open"
      type="button"
      @click="openThread(c.threadId)"
    >
      <img class="avatar" :src="c.avatar" alt="" />
      <span class="rail-label">{{ c.title }}</span>
    </button>

    <div class="rail-spacer" />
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
</template>
