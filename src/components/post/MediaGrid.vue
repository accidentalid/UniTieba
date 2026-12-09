<script setup lang="ts">
import { computed } from 'vue'
import Icon from '../ui/Icon.vue'
import { openModal } from '../../stores/ui'
import { settings } from '../../stores/settings.ts'

const props = withDefaults(
  defineProps<{
    images?: string[]
    /** 高清/原图预览列表（与 images 按下标对应）；缺省时退回 images。 */
    fullImages?: string[]
    compact?: boolean
  }>(),
  {
    images: () => [],
    fullImages: () => [],
    compact: false
  }
)

const single = computed(() => settings.imageGridMode === 'list' && !props.compact)
const shown = computed(() => {
  if (props.compact) return props.images.slice(0, 1)
  if (single.value) return props.images.slice(0, 9)
  return props.images.slice(0, 3)
})
const resolvedFull = computed(() =>
  props.images.map((thumb, idx) => props.fullImages[idx] || thumb).filter((url): url is string => Boolean(url))
)

function fullAt(i: number): string {
  return props.fullImages[i] || props.images[i] || ''
}

function open(i: number): void {
  openModal('lightbox', { images: resolvedFull.value, index: i })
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
      <img
        :src="src"
        :data-preview="fullAt(i)"
        :data-full-src="fullAt(i)"
        :data-full-list="JSON.stringify(resolvedFull)"
        :data-full-index="i"
        alt=""
        loading="lazy"
        draggable="false"
      />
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
