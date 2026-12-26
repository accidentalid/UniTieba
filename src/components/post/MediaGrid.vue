<script setup lang="ts">
import { computed, reactive, watch, inject } from 'vue'
import Icon from '../ui/Icon.vue'
import { openCtx, openModal } from '../../stores/ui.ts'
import { galleryKey } from '../../lib/gallery.ts'
import { settings } from '../../stores/settings.ts'

const props = withDefaults(
  defineProps<{
    owner?: number
    offset?: number
    images?: string[]
    /** 高清/原图预览列表（与 images 按下标对应）；缺省时退回 images。 */
    fullImages?: string[]
    compact?: boolean
    /** 列表卡片模式：使用固定大小的清晰缩略图框裁剪展示，超长图仅露出一截并在点开看图器后展开原图。 */
    fixedThumb?: boolean
  }>(),
  {
    images: () => [],
    fullImages: () => [],
    offset: 0,
    compact: false,
    fixedThumb: false
  }
)

const longFlags = reactive<Record<number, boolean>>({})
watch(
  () => props.images,
  () => {
    for (const key of Object.keys(longFlags)) delete longFlags[Number(key)]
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

function isLong(i: number): boolean {
  return Boolean(props.fixedThumb && !props.compact && (shown.value.length === 1 || single.value) && longFlags[i])
}

function onImgLoad(i: number, event: Event): void {
  if (!props.fixedThumb || props.compact) return
  const img = event.target
  if (!(img instanceof HTMLImageElement) || !img.naturalWidth) return
  longFlags[i] = img.naturalHeight / img.naturalWidth >= 1.5
}

const getGallery = inject(galleryKey, null)
function preview(i: number) {
  const owner = props.owner
  if (owner !== undefined && getGallery) {
    const gallery = getGallery()
    const images = gallery.filter((img) => img.owner === owner).map((img) => img.url)
    if (images.length) return { images, index: i + props.offset, gallery: { frames: gallery, owner } }
  }
  return { images: resolvedFull.value, index: i }
}
function open(i: number) {
  openModal('lightbox', preview(i))
}
function imageMenu(e: MouseEvent, i: number) {
  openCtx('image', e, { ...preview(i), src: fullAt(i), selected: window.getSelection()?.toString().trim() })
}
</script>

<template>
  <div
    v-if="images.length"
    class="mgrid"
    :class="{
      n1: shown.length === 1 && !single,
      n2: shown.length === 2 && !single,
      list: single,
      'is-thumb': fixedThumb && !compact
    }"
  >
    <div
      v-for="(src, i) in shown"
      :key="i"
      class="mgrid-item"
      :class="{ compact, 'is-long': isLong(i) }"
      role="button"
      :aria-label="'查看第 ' + (offset + i + 1) + ' 张图片'"
      tabindex="0"
      @contextmenu="imageMenu($event, i)"
      @click.stop="open(i)"
      @keydown.enter.stop="open(i)"
    >
      <img
        :src="src"
        :data-preview="fullAt(i)"
        :data-full-src="fullAt(i)"
        alt=""
        loading="lazy"
        draggable="false"
        @load="onImgLoad(i, $event)"
      />
      <div v-if="compact && images.length > 1" class="mgrid-badge">
        <Icon name="imageMultiple" :size="12" />{{ images.length }}
      </div>
      <div v-else-if="!compact && !single && i === 2 && images.length > 3" class="mgrid-more">
        +{{ images.length - 3 }}
      </div>
      <div v-else-if="isLong(i)" class="mgrid-tag">长图</div>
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
