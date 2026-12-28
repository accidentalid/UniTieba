<script setup lang="ts">
import { t } from '../../lib/i18n.ts'
/* 正文按图片比例排版，参考 Oolong 的 PostBody.kt / PostImage。 */
import { computed, reactive, inject, nextTick } from 'vue'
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
    /** 正文的图片尺寸按下标对应，先预留版面，图片加载后再以真实比例为准。 */
    dimensions?: { width: number; height: number }[]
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

const portraitRatio = 1.5
const foldRatio = 4
const loadedRatios = reactive(new Map<string, number>())
const expanded = reactive(new Map<number, string>())

const single = computed(() => settings.imageGridMode === 'list' && !props.compact)
const shown = computed(() => {
  const reading = !!props.dimensions && !props.compact
  // 正文的第 4 张及后续图片也可能是长截图。数量上限只用于列表预览。
  const images = reading ? props.images : props.images.slice(0, props.compact ? 1 : single.value ? 9 : 3)
  const ownRow = single.value || props.images.length === 1
  return images.map((src, i) => {
    const size = props.dimensions?.[i]
    const ratio = loadedRatios.get(src) ?? (size && size.width > 0 && size.height > 0 ? size.height / size.width : 0)
    const foldable = reading && ratio > foldRatio
    return {
      src,
      ratio,
      inline: reading && (ownRow || ratio >= portraitRatio),
      foldable,
      folded: foldable && expanded.get(i) !== src,
      longThumb: props.fixedThumb && !props.compact && ownRow && ratio >= portraitRatio
    }
  })
})
const resolvedFull = computed(() =>
  props.images.map((thumb, idx) => props.fullImages[idx] || thumb).filter((url): url is string => Boolean(url))
)

function fullAt(i: number): string {
  return props.fullImages[i] || props.images[i] || ''
}

async function toggleFold(event: MouseEvent, i: number, src: string) {
  const button = event.currentTarget as HTMLButtonElement
  const scroller = button.closest<HTMLElement>('.pane-scroll, .sr-list')
  const opening = expanded.get(i) !== src
  // 窄窗展开时按钮会换到图底，固定图片起点。收起时以按钮为锚，避免跳到后面几层。
  const anchor = opening ? button.parentElement! : button
  const top = anchor.getBoundingClientRect().top
  if (opening) expanded.set(i, src)
  else expanded.delete(i)
  await nextTick()
  if (!scroller || !anchor.isConnected) return
  const delta = anchor.getBoundingClientRect().top - top
  if (opening || delta < 0) scroller.scrollTop += delta
}

function onImgLoad(src: string, event: Event): void {
  if (props.compact) return
  const img = event.target
  if (img instanceof HTMLImageElement && img.naturalWidth && img.naturalHeight) {
    loadedRatios.set(src, img.naturalHeight / img.naturalWidth)
  }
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
      v-for="({ src, ratio, inline, foldable, folded, longThumb }, i) in shown"
      :key="i + ':' + src"
      class="mgrid-cell"
      :class="{ 'is-inline': inline, 'is-folded': folded, 'is-expanded': foldable && !folded }"
    >
      <div
        class="mgrid-item"
        :class="{ compact, 'is-long': longThumb }"
        role="button"
        :aria-label="t(`查看第 ${offset + i + 1} 张图片`, `View image ${offset + i + 1}`)"
        tabindex="0"
        @contextmenu="imageMenu($event, i)"
        @click.stop="open(i)"
        @keydown.enter.stop="open(i)"
      >
        <img
          :src="src"
          :data-preview="foldable && !folded ? undefined : fullAt(i)"
          :data-full-src="fullAt(i)"
          alt=""
          loading="lazy"
          draggable="false"
          :style="inline && ratio ? { aspectRatio: 'auto 1 / ' + ratio } : undefined"
          @load="onImgLoad(src, $event)"
        />
        <div v-if="compact && images.length > 1" class="mgrid-badge">
          <Icon name="imageMultiple" :size="12" />{{ images.length }}
        </div>
        <div v-else-if="!compact && !single && i === 2 && images.length > shown.length" class="mgrid-more">
          +{{ images.length - 3 }}
        </div>
        <div v-else-if="longThumb" class="mgrid-tag">{{ t('长图', 'Tall image') }}</div>
      </div>
      <button
        v-if="foldable"
        type="button"
        class="mgrid-expand"
        :aria-expanded="!folded"
        @click.stop="toggleFold($event, i, src)"
      >
        {{ folded ? t('展开长图', 'Expand image') : t('收起长图', 'Collapse image') }}
        <Icon :name="folded ? 'chevronDown' : 'chevronUp'" :size="14" />
      </button>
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
