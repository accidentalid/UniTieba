<script setup>
import { ref, computed } from 'vue'
import Icon from '../ui/Icon.vue'
import SegmentedControl from '../ui/SegmentedControl.vue'
import { content, unreadCount, markAllRead } from '../../stores/content.js'
import { openThread, navTo } from '../../stores/workspace.js'
import { closePopover, openModal } from '../../stores/ui'
import { settings } from '../../stores/settings.js'
import { CURRENT_USER } from '../../lib/data.js'

const cat = ref('replies')
const cats = computed(() => [
  { value: 'replies', label: `回复 ${content.messages.replies.filter((m) => m.unread).length || ''}`.trim() },
  { value: 'mentions', label: `提及 ${content.messages.mentions.filter((m) => m.unread).length || ''}`.trim() },
  { value: 'likes', label: `赞 ${content.messages.likes.filter((m) => m.unread).length || ''}`.trim() }
])
const list = computed(() => content.messages[cat.value] || [])

function open(m) {
  m.unread = false
  closePopover()
  if (m.threadId) openThread(m.threadId)
}
</script>

<template>
  <div class="popover notif-pop" style="width: 380px">
    <div class="pop-head">
      <span
        >通知
        <span v-if="unreadCount" class="badge badge-hot num" style="margin-left: 6px">{{ unreadCount }} 新</span></span
      >
      <span style="display: flex; gap: 4px; align-items: center">
        <button
          class="icon-btn icon-btn-sm"
          type="button"
          :title="settings.dnd ? '已开启免打扰' : '免打扰'"
          :class="{ 'is-active': settings.dnd }"
          @click="settings.dnd = !settings.dnd"
        >
          <Icon :name="settings.dnd ? 'bellOff' : 'bell'" :size="16" />
        </button>
        <button class="btn btn-ghost btn-xs" type="button" @click="markAllRead()">全部已读</button>
      </span>
    </div>
    <div style="padding: 2px 6px 6px">
      <SegmentedControl v-model="cat" :options="cats" style="width: 100%" />
    </div>
    <div class="scroll" style="max-height: 420px; padding: 2px">
      <button
        v-for="m in list"
        :key="m.id"
        class="notif"
        :class="{ 'is-unread': m.unread }"
        type="button"
        @click="open(m)"
      >
        <img class="avatar" :src="m.avatar" alt="" style="width: 36px; height: 36px" />
        <span class="notif-body">
          <span class="notif-top"
            ><b>{{ m.author }}</b
            ><span class="notif-time">{{ m.time }}</span></span
          >
          <span class="notif-text">{{ m.content }}</span>
          <span class="notif-thread">{{ m.threadTitle }}</span>
        </span>
        <span v-if="m.unread" class="unread-dot" />
      </button>
      <div v-if="!list.length" class="empty" style="padding: 28px"><Icon name="bellOff" :size="28" />暂无通知</div>
    </div>
    <div class="pop-actions">
      <button
        class="btn btn-sm"
        type="button"
        @click="
          () => {
            navTo('profile')
            closePopover()
          }
        "
      >
        <Icon name="navProfile" :size="16" />个人中心
      </button>
      <button
        class="btn btn-sm"
        type="button"
        @click="
          () => {
            openModal('account')
            closePopover()
          }
        "
      >
        <Icon name="user" :size="16" />切换账号
      </button>
      <span class="spacer" />
      <img :src="CURRENT_USER.avatar" alt="" style="width: 24px; height: 24px; border-radius: 50%" />
    </div>
  </div>
</template>

<style scoped>
.notif-pop :deep(.seg) {
  display: flex;
  width: 100%;
}
.notif-pop :deep(.seg-btn) {
  flex: 1;
}
.notif {
  display: flex;
  gap: 10px;
  width: 100%;
  padding: 10px;
  border-radius: var(--radius-sm);
  text-align: left;
  align-items: flex-start;
  position: relative;
}
.notif:hover {
  background: var(--bg-subtle-hover);
}
.notif.is-unread {
  background: var(--accent-soft);
}
.notif-body {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 3px;
}
.notif-top {
  display: flex;
  justify-content: space-between;
  font-size: var(--fs-sm);
  color: var(--text-1);
}
.notif-time {
  color: var(--text-3);
  font-size: var(--fs-xs);
}
.notif-text {
  font-size: var(--fs-sm);
  color: var(--text-2);
  line-height: 1.5;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}
.notif-thread {
  font-size: var(--fs-xs);
  color: var(--text-3);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.unread-dot {
  width: 8px;
  height: 8px;
  border-radius: 50%;
  background: var(--accent);
  margin-top: 6px;
  flex-shrink: 0;
}
.spacer {
  flex: 1;
}
</style>
