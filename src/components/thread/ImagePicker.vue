/* 图片选择区：缩略图 + 「插入图片」/「原图」开关 / 水印选项。回帖框、发新帖弹窗共用。 */
<script setup lang="ts">
import { t } from '../../lib/i18n.ts'
import { ref } from 'vue'
import Icon from '../ui/Icon.vue'
import type { PictureWatermark } from '../../bindings'
import { MAX_IMAGES } from '../../composables/useImages'

const props = withDefaults(
  defineProps<{
    images: { picId: string; url: string }[]
    uploading: boolean
    saveOrigin?: boolean
    watermark?: PictureWatermark
  }>(),
  {
    saveOrigin: false,
    watermark: 'none'
  }
)

const emit = defineEmits<{
  picked: [files: File[]]
  remove: [picId: string]
  'update:saveOrigin': [value: boolean]
  'update:watermark': [value: PictureWatermark]
}>()

const picker = ref<HTMLInputElement | null>(null)

function pick() {
  picker.value?.click()
}

function onPicked(event: Event) {
  const input = event.target as HTMLInputElement
  const files = Array.from(input.files ?? [])
  // 同一个文件连选两次也要能触发 change
  input.value = ''
  emit('picked', files)
}

function onWatermarkChange(event: Event) {
  const select = event.target as HTMLSelectElement
  emit('update:watermark', select.value as PictureWatermark)
}
</script>

<template>
  <div class="pick">
    <div v-if="props.images.length" class="thumbs">
      <div v-for="image in props.images" :key="image.picId" class="thumb">
        <img :src="image.url" alt="" draggable="false" />
        <button
          class="icon-btn icon-btn-sm thumb-del"
          type="button"
          :title="t('移除', 'Remove')"
          @click="emit('remove', image.picId)"
        >
          <Icon name="closeSm" :size="12" />
        </button>
      </div>
    </div>
    <div class="tools">
      <input ref="picker" type="file" accept="image/*" multiple hidden @change="onPicked" />
      <button
        class="icon-btn icon-btn-sm"
        type="button"
        :title="t('插入图片（支持粘贴或拖拽图片）', 'Add images (you can also paste or drop them here)')"
        :disabled="props.images.length >= MAX_IMAGES || props.uploading"
        @click="pick"
      >
        <Icon name="imageAdd" :size="16" />
      </button>
      <slot name="before" />
      <button
        class="chip opt-chip"
        :class="{ 'is-on': props.saveOrigin }"
        type="button"
        :title="
          t(
            '上传未压缩原图（GIF/PNG/JPEG 10 MB 内直通）',
            'Upload original GIF, PNG or JPEG images up to 10 MB without compression'
          )
        "
        @click="emit('update:saveOrigin', !props.saveOrigin)"
      >
        {{ t('原图', 'Original') }}
      </button>
      <select
        class="wm-select"
        :aria-label="t('图片水印', 'Image watermark')"
        :value="props.watermark"
        @change="onWatermarkChange"
      >
        <option value="none">{{ t('无水印', 'No watermark') }}</option>
        <option value="forumName">{{ t('吧名水印', 'Forum name') }}</option>
        <option value="userName">{{ t('用户名水印', 'Username') }}</option>
      </select>
      <span v-if="props.uploading" class="pick-note"
        ><span class="mini-spinner"></span>{{ t('图片上传中…', 'Uploading images…') }}</span
      >
      <slot />
    </div>
  </div>
</template>

<style scoped>
.thumbs {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  margin-top: 8px;
}
.thumb {
  position: relative;
  width: 64px;
  height: 64px;
  border-radius: var(--radius-sm);
  overflow: hidden;
}
.thumb img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}
.thumb-del {
  position: absolute;
  top: 2px;
  right: 2px;
  color: #fff;
  background: rgba(0, 0, 0, 0.55);
}
.tools {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px;
  margin-top: 6px;
  padding-top: 6px;
  border-top: 1px solid var(--stroke);
}
.opt-chip {
  height: 24px;
  padding: 0 9px;
  font-size: var(--fs-2xs);
  background: transparent;
  box-shadow: inset 0 0 0 1px var(--stroke-strong);
  color: var(--text-2);
}
.opt-chip:hover {
  background: var(--bg-subtle);
  color: var(--text-1);
}
.opt-chip.is-on {
  background: var(--accent-soft);
  color: var(--accent);
  box-shadow: inset 0 0 0 1px var(--accent-border);
}
.wm-select {
  height: 24px;
  padding: 0 6px;
  border: 0;
  border-radius: var(--radius-xs);
  background: var(--bg-subtle);
  color: var(--text-2);
  font-size: var(--fs-2xs);
  outline: none;
  cursor: pointer;
}
.wm-select:hover {
  background: var(--bg-subtle-hover);
  color: var(--text-1);
}
.pick-note {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  font-size: var(--fs-2xs);
  color: var(--text-3);
}
.mini-spinner {
  width: 12px;
  height: 12px;
  border-radius: 50%;
  border: 2px solid var(--stroke-strong);
  border-top-color: var(--accent);
  animation: spin 0.7s linear infinite;
}
</style>
