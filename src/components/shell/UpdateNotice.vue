<script setup lang="ts">
import { isChinese, t } from '../../lib/i18n.ts'
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import { navOpen, settings } from '../../stores/settings.ts'
import { closePopover, openModal, toast, ui } from '../../stores/ui.ts'
import { dismissUpdateNotice, updateNotice } from '../../stores/updates.ts'
import UpdateNoticeHeading from './UpdateNoticeHeading.vue'

const root = ref<HTMLElement>()
const trigger = ref<HTMLButtonElement>()
const compactOpen = computed(() => ui.popover === 'update')
let timer: number | undefined
let pinned = false
let blockHover = false

function close() {
  window.clearTimeout(timer)
  pinned = false
  if (compactOpen.value) closePopover()
}

function hover() {
  window.clearTimeout(timer)
  if (!navOpen.value && !blockHover && updateNotice.value && !ui.modal && !ui.popover) {
    ui.popover = 'update'
  }
}

function leave() {
  blockHover = false
  if (!compactOpen.value || pinned) return
  window.clearTimeout(timer)
  timer = window.setTimeout(() => {
    if (!pinned && !root.value?.contains(document.activeElement)) close()
  }, 145)
}

function focusOut(event: FocusEvent) {
  if (event.relatedTarget instanceof Node && root.value?.contains(event.relatedTarget)) return
  close()
}

function showDetails() {
  if (!updateNotice.value) return
  closePopover()
  openModal('update', { release: updateNotice.value })
}

function activate() {
  if (navOpen.value) showDetails()
  else if (pinned) dismiss()
  else {
    pinned = true
    ui.popover = 'update'
  }
}

function dismiss() {
  if (navOpen.value) dismissUpdateNotice()
  else {
    blockHover = true
    trigger.value?.focus()
  }
  close()
}

function escape(event: KeyboardEvent) {
  if (!compactOpen.value) return
  event.stopPropagation()
  event.preventDefault()
  dismiss()
}

function disable() {
  closePopover()
  settings.checkUpdatesOnStartup = false
  toast(
    t(
      '已关闭更新提醒，可在「设置 → 关于」重新开启',
      'Update notifications are off. Turn them back on in Settings → About.'
    ),
    { icon: 'bellOff', duration: 3300 }
  )
}

watch(compactOpen, (open) => {
  if (!open) pinned = false
})
watch([navOpen, updateNotice, () => ui.modal], () => {
  blockHover = false
  close()
})
onBeforeUnmount(close)
</script>

<template>
  <Transition name="notice-life">
    <div
      v-if="updateNotice"
      ref="root"
      data-popover-root
      class="update-anchor"
      @keydown.esc="escape"
      @pointerenter="hover"
      @pointerleave="leave"
      @focusout="focusOut"
    >
      <div
        class="notice-inline"
        :class="{ 'update-note': navOpen }"
        :role="navOpen ? 'region' : undefined"
        :aria-label="navOpen ? t('更新提醒', 'Update notification') : undefined"
      >
        <div class="notice-surface"></div>
        <div class="notice-heading" :inert="!navOpen">
          <UpdateNoticeHeading :release="updateNotice" inline @dismiss="dismiss" />
        </div>
        <button
          ref="trigger"
          type="button"
          class="btn btn-primary notice-primary"
          :class="navOpen ? 'update-now' : 'update-trigger'"
          :aria-expanded="navOpen ? undefined : compactOpen"
          :aria-label="
            navOpen
              ? t('立即更新', 'Update now')
              : t(
                  `发现新版本 ${updateNotice.latestVersion}，查看更新`,
                  `Version ${updateNotice.latestVersion} is available. View update`
                )
          "
          :aria-controls="compactOpen ? 'update-note' : undefined"
          @click="activate"
          @focus="hover"
        >
          <span v-if="isChinese" class="notice-prefix">立即</span>
          <span>{{ t('更新', navOpen ? 'Update now' : 'Update') }}</span>
        </button>
        <button
          type="button"
          class="btn btn-ghost btn-sm notice-secondary"
          :class="{ 'update-disable': navOpen }"
          :inert="!navOpen"
          :title="t('可在设置 → 关于中重新开启', 'Turn notifications back on in Settings → About')"
          @click="disable"
        >
          {{ t('不再提醒', 'Turn off') }}
        </button>
      </div>
      <Transition name="update-fade">
        <div v-if="compactOpen && !navOpen" class="update-position update-popup" @pointerenter="hover">
          <section id="update-note" class="update-note" :aria-label="t('更新提醒', 'Update notification')">
            <UpdateNoticeHeading :release="updateNotice" @dismiss="dismiss" />
            <div class="update-actions">
              <button class="btn btn-primary btn-sm update-now" type="button" @click="showDetails">
                {{ t('立即更新', 'Update now') }}
              </button>
              <button
                class="btn btn-ghost btn-sm update-disable"
                :title="t('可在设置 → 关于中重新开启', 'Turn notifications back on in Settings → About')"
                type="button"
                @click="disable"
              >
                {{ t('不再提醒', 'Turn off') }}
              </button>
            </div>
          </section>
        </div>
      </Transition>
    </div>
  </Transition>
</template>
