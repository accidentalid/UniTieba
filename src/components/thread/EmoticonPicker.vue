<script setup lang="ts">
import { t } from '../../lib/i18n.ts'
/* 贴吧表情选择器：点图标弹出常用官方表情网格，点选后插入 `#(表情名)`。 */
import { nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import Icon from '../ui/Icon.vue'
import { DEFAULT_EMOTICONS } from '../../lib/emoticons.ts'

const props = withDefaults(defineProps<{ disabled?: boolean; compact?: boolean }>(), {
  disabled: false,
  compact: false
})
const emit = defineEmits<{ select: [code: string]; openChange: [open: boolean] }>()

const open = ref(false)
const anchor = ref<HTMLElement | null>(null)
const trigger = ref<HTMLButtonElement>()

watch(open, (val) => emit('openChange', val))

async function toggle(event: MouseEvent) {
  if (props.disabled) return
  open.value = !open.value
  if (props.compact && open.value && event.detail === 0) {
    await nextTick()
    if (open.value) anchor.value?.querySelector<HTMLButtonElement>('.emo-cell')?.focus()
  }
}

function close() {
  if (!open.value) return false
  open.value = false
  if (anchor.value?.contains(document.activeElement)) trigger.value?.focus()
  return true
}
defineExpose({ close })

// 紧凑模式下用方向键浏览八列网格，让 Tab 一次即可回到输入框。
function moveFocus(event: KeyboardEvent) {
  if (!props.compact || !open.value || event.altKey || event.ctrlKey || event.isComposing) return
  const offsets: Record<string, number> = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -8, ArrowDown: 8 }
  const offset = offsets[event.key]
  if (!offset || !(event.target instanceof HTMLButtonElement)) return
  const cells = Array.from(anchor.value?.querySelectorAll<HTMLButtonElement>('.emo-cell') ?? [])
  const current = cells.indexOf(event.target)
  event.preventDefault()
  cells[current < 0 ? 0 : current + offset]?.focus()
}

function onFocusOut(event: FocusEvent) {
  if (props.compact && !anchor.value?.contains(event.relatedTarget as Node | null)) open.value = false
}

function choose(code: string): void {
  if (props.disabled) return
  emit('select', code)
  open.value = false
}

function onDocDown(event: PointerEvent): void {
  if (!open.value) return
  const target = event.target
  if (!(target instanceof Node) || !anchor.value?.contains(target)) {
    open.value = false
  }
}

onMounted(() => document.addEventListener('pointerdown', onDocDown, true))
onBeforeUnmount(() => document.removeEventListener('pointerdown', onDocDown, true))
</script>

<template>
  <div ref="anchor" class="emo-anchor" :class="{ compact }" @keydown="moveFocus" @focusout="onFocusOut">
    <button
      ref="trigger"
      class="icon-btn icon-btn-sm"
      :class="{ 'is-active': open }"
      type="button"
      :title="t('插入表情', 'Insert emoticon')"
      :aria-expanded="open"
      :disabled="disabled"
      @mousedown.prevent
      @click.stop="toggle"
    >
      <Icon name="smile" :size="16" />
    </button>
    <Transition name="pop" :css="!compact">
      <div
        v-if="open"
        class="emo-pop scroll"
        role="listbox"
        :aria-label="t('贴吧表情', 'Tieba emoticons')"
        @mousedown.prevent
      >
        <button
          v-for="item in DEFAULT_EMOTICONS"
          :key="item.id"
          class="emo-cell"
          type="button"
          :tabindex="compact ? -1 : undefined"
          :title="item.name"
          @click="choose(item.code)"
        >
          <img :src="item.url" :alt="item.name" loading="lazy" draggable="false" />
        </button>
      </div>
    </Transition>
  </div>
</template>

<style scoped>
.emo-anchor {
  position: relative;
  display: inline-flex;
}
.emo-pop {
  position: absolute;
  left: 0;
  bottom: calc(100% + 8px);
  z-index: 90;
  width: 286px;
  max-height: 210px;
  padding: 8px;
  border-radius: var(--radius-md);
  background: var(--bg-surface);
  box-shadow: var(--shadow-pop);
  display: grid;
  grid-template-columns: repeat(8, minmax(0, 1fr));
  gap: 4px;
  transform-origin: bottom left;
}
.emo-cell {
  display: grid;
  place-items: center;
  width: 30px;
  height: 30px;
  border-radius: var(--radius-xs);
  transition:
    background var(--dur-1),
    transform var(--dur-1);
}
.emo-cell:hover {
  background: var(--bg-subtle-hover);
  transform: scale(1.1);
}
.emo-cell img {
  width: 22px;
  height: 22px;
}
.compact .emo-pop {
  width: min(286px, 100vw - 2 * var(--space-md));
  max-height: min(210px, 54vh);
  scrollbar-gutter: auto;
}
.compact .emo-cell {
  width: 100%;
}
</style>
