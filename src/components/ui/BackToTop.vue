<script setup lang="ts">
import { t } from '../../lib/i18n.ts'
/* 窗格内悬浮「回到顶部」按钮：滚动超过阈值时出现，兼容单页与双栏分屏。 */
import { onActivated, onBeforeUnmount, onDeactivated, onMounted, ref } from 'vue'
import Icon from './Icon.vue'

const THRESHOLD = 480

const visible = ref(false)
const anchor = ref<HTMLElement | null>(null)
let scroller: HTMLElement | null = null

function updateVisible(): void {
  visible.value = !!scroller && scroller.scrollTop > THRESHOLD
}

function attach(): void {
  detach()
  scroller = anchor.value?.closest<HTMLElement>('.pane-scroll') ?? null
  if (!scroller) return
  scroller.addEventListener('scroll', updateVisible, { passive: true })
  updateVisible()
}

function detach(): void {
  scroller?.removeEventListener('scroll', updateVisible)
  scroller = null
}

function toTop(): void {
  scroller?.scrollTo({ top: 0, behavior: 'smooth' })
}

onMounted(attach)
onActivated(attach)
onDeactivated(detach)
onBeforeUnmount(detach)
</script>

<template>
  <div ref="anchor" class="btt-dock">
    <Transition name="btt">
      <button
        v-show="visible"
        class="btt-btn"
        type="button"
        :title="t('回到顶部', 'Back to top')"
        :aria-label="t('回到顶部', 'Back to top')"
        @click="toTop"
      >
        <Icon name="arrowUp" :size="18" />
      </button>
    </Transition>
  </div>
</template>

<style scoped>
.btt-dock {
  position: sticky;
  bottom: 24px;
  z-index: 15;
  height: 0;
  overflow: visible;
  display: flex;
  justify-content: flex-end;
  pointer-events: none;
}
.btt-btn {
  pointer-events: auto;
  transform: translateY(-44px);
  width: 40px;
  height: 40px;
  border-radius: 50%;
  display: grid;
  place-items: center;
  background: var(--bg-surface);
  color: var(--text-1);
  box-shadow:
    0 0 0 1px var(--stroke-strong),
    var(--shadow-md);
  transition:
    background var(--dur-1),
    color var(--dur-1),
    transform var(--dur-1),
    box-shadow var(--dur-1);
}
.btt-btn:hover {
  background: var(--bg-subtle-hover);
  color: var(--accent);
  box-shadow:
    0 0 0 1px var(--accent-border),
    var(--shadow-lg);
}
.btt-btn:active {
  transform: translateY(-44px) scale(0.94);
}
.btt-enter-active,
.btt-leave-active {
  transition:
    opacity var(--dur-2) var(--ease-out),
    transform var(--dur-2) var(--ease-out);
}
.btt-enter-from,
.btt-leave-to {
  opacity: 0;
  transform: translateY(-32px) scale(0.9);
}
</style>
