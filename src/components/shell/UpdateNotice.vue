<script setup lang="ts">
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
  toast('已关闭更新提醒，可在「设置 → 关于」重新开启', { icon: 'bellOff', duration: 3300 })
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
        :aria-label="navOpen ? '更新提醒' : undefined"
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
          :aria-label="navOpen ? '立即更新' : '发现新版本 ' + updateNotice.latestVersion + '，查看更新'"
          :aria-controls="compactOpen ? 'update-note' : undefined"
          @click="activate"
          @focus="hover"
        >
          <span class="notice-prefix">立即</span><span>更新</span>
        </button>
        <button
          type="button"
          class="btn btn-ghost btn-sm notice-secondary"
          :class="{ 'update-disable': navOpen }"
          :inert="!navOpen"
          title="可在设置 → 关于中重新开启"
          @click="disable"
        >
          不再提醒
        </button>
      </div>
      <Transition name="update-fade">
        <div v-if="compactOpen && !navOpen" class="update-position update-popup" @pointerenter="hover">
          <section id="update-note" class="update-note" aria-label="更新提醒">
            <UpdateNoticeHeading :release="updateNotice" @dismiss="dismiss" />
            <div class="update-actions">
              <button class="btn btn-primary btn-sm update-now" type="button" @click="showDetails">立即更新</button>
              <button
                class="btn btn-ghost btn-sm update-disable"
                title="可在设置 → 关于中重新开启"
                type="button"
                @click="disable"
              >
                不再提醒
              </button>
            </div>
          </section>
        </div>
      </Transition>
    </div>
  </Transition>
</template>
