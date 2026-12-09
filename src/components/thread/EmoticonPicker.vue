<script setup lang="ts">
/* 贴吧表情选择器：点图标弹出常用官方表情网格，点选后插入 `#(表情名)`。 */
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'
import Icon from '../ui/Icon.vue'
import { DEFAULT_EMOTICONS } from '../../lib/emoticons'

const props = withDefaults(defineProps<{ disabled?: boolean }>(), {
  disabled: false
})
const emit = defineEmits<{ select: [code: string]; openChange: [open: boolean] }>()

const open = ref(false)
const anchor = ref<HTMLElement | null>(null)

watch(open, (val) => emit('openChange', val))

function toggle(): void {
  if (props.disabled) return
  open.value = !open.value
}

function choose(code: string): void {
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
  <div ref="anchor" class="emo-anchor">
    <button
      class="icon-btn icon-btn-sm"
      :class="{ 'is-active': open }"
      type="button"
      title="插入表情"
      :disabled="disabled"
      @mousedown.prevent
      @click.stop="toggle"
    >
      <Icon name="smile" :size="16" />
    </button>
    <Transition name="pop">
      <div v-if="open" class="emo-pop scroll" role="listbox" aria-label="贴吧表情" @mousedown.prevent>
        <button
          v-for="item in DEFAULT_EMOTICONS"
          :key="item.id"
          class="emo-cell"
          type="button"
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
</style>
