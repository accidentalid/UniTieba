<script setup>
import { computed } from 'vue'
import Icon from '../ui/Icon.vue'
import { openModal } from '../../stores/ui'
import { settings } from '../../stores/settings.ts'

const props = defineProps({
  images: { type: Array, default: () => [] },
  compact: { type: Boolean, default: false }
})
const single = computed(() => settings.imageGridMode === 'list' && !props.compact)
const shown = computed(() => {
  if (props.compact) return props.images.slice(0, 1)
  if (single.value) return props.images.slice(0, 9)
  return props.images.slice(0, 3)
})

function open(i) {
  openModal('lightbox', { images: props.images, index: i })
}
</script>

<template>
  <div
    v-if="images.length"
    class="mgrid"
    :class="{ n1: shown.length === 1 && !single, n2: shown.length === 2 && !single, list: single }"
  >
    <div
      v-for="(src, i) in shown"
      :key="i"
      class="mgrid-item"
      :class="{ compact }"
      role="button"
      tabindex="0"
      @click.stop="open(i)"
      @keydown.enter.stop="open(i)"
    >
      <img :src="src" :data-preview="src" alt="" loading="lazy" draggable="false" />
      <div v-if="compact && images.length > 1" class="mgrid-badge">
        <Icon name="imageMultiple" :size="12" />{{ images.length }}
      </div>
      <div v-else-if="!compact && !single && i === 2 && images.length > 3" class="mgrid-more">
        +{{ images.length - 3 }}
      </div>
    </div>
  </div>
</template>

<style scoped>
.mgrid.list {
  grid-template-columns: minmax(0, 1fr);
  gap: 6px;
}
.mgrid.list .mgrid-item img {
  border-radius: var(--radius-sm);
}
</style>
