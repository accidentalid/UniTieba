<script setup lang="ts">
import { t } from '../../lib/i18n.ts'
import { computed, type PropType } from 'vue'
import Icon from '../ui/Icon.vue'
import { type Tab, ws, tabTitle, tabIcon, isReader } from '../../stores/workspace.ts'

const props = defineProps({
  tab: { type: Object as PropType<Tab>, required: true },
  pos: { type: Number, default: 0 },
  count: { type: Number, default: 0 }
})
const emit = defineEmits<{
  select: [tab: Tab]
  close: [tab: Tab]
  ctx: [event: MouseEvent, tab: Tab]
  pointerdown: [event: PointerEvent, tab: Tab]
}>()

const isActive = computed(() => props.tab.active)
const paneFocused = computed(() => ws.focused === props.tab.pane)
const title = computed(() => tabTitle(props.tab))
const icon = computed(() => tabIcon(props.tab))
const reader = computed(() => isReader(props.tab))

const dropBefore = computed(
  () =>
    ws.drag &&
    ws.drag.over &&
    ws.drag.over.kind === 'strip' &&
    ws.drag.over.pane === props.tab.pane &&
    ws.drag.over.index === props.pos
)
const dropAfter = computed(
  () =>
    ws.drag &&
    ws.drag.over &&
    ws.drag.over.kind === 'strip' &&
    ws.drag.over.pane === props.tab.pane &&
    ws.drag.over.index === props.pos + 1 &&
    props.pos + 1 === props.count
)
const dragging = computed(() => ws.drag && ws.drag.id === props.tab.id)
</script>

<template>
  <div
    class="tab"
    :class="{
      'is-active': isActive,
      'is-idle-active': isActive && !paneFocused,
      'is-dragging': dragging,
      'is-drop-before': dropBefore,
      'is-drop-after': dropAfter
    }"
    :data-tab-id="tab.id"
    role="tab"
    :aria-selected="isActive"
    :title="title"
    @click="emit('select', tab)"
    @pointerdown="emit('pointerdown', $event, tab)"
    @auxclick.middle.prevent="emit('close', tab)"
    @contextmenu="emit('ctx', $event, tab)"
  >
    <img v-if="icon.kind === 'forum'" class="tab-favicon" :src="icon.avatar" alt="" draggable="false" />
    <Icon v-else :name="icon.name" :size="16" class="tab-favicon-icon" />
    <span class="tab-title selectable">{{ title }}</span>
    <span v-if="reader" class="tab-dot" :title="t('阅读视图', 'Reader view')" />
    <button
      class="tab-close"
      type="button"
      :title="t('关闭标签页 (Ctrl+W)', 'Close tab (Ctrl+W)')"
      @pointerdown.stop
      @click.stop="emit('close', tab)"
    >
      <Icon name="closeSm" :size="13" />
    </button>
  </div>
</template>
