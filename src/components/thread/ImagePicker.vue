/* 图片选择区：缩略图 + 「插入图片」按钮。回帖框、发新帖弹窗共用。 * 状态由父组件经 useImages
持有，这里只负责展示与事件。 */
<script setup lang="ts">
import { ref, toRefs } from 'vue'
import Icon from '../ui/Icon.vue'
import { MAX_IMAGES } from '../../composables/useImages'

const props = defineProps<{
  images: { picId: string; url: string }[]
  uploading: boolean
}>()
const emit = defineEmits<{
  picked: [files: File[]]
  remove: [picId: string]
}>()
const { images, uploading } = toRefs(props)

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
</script>

<template>
  <div class="pick">
    <div v-if="images.length" class="thumbs">
      <div v-for="image in images" :key="image.picId" class="thumb">
        <img :src="image.url" alt="" draggable="false" />
        <button class="icon-btn icon-btn-sm thumb-del" type="button" title="移除" @click="emit('remove', image.picId)">
          <Icon name="closeSm" :size="12" />
        </button>
      </div>
    </div>
    <div class="tools">
      <input ref="picker" type="file" accept="image/*" multiple hidden @change="onPicked" />
      <button
        class="icon-btn icon-btn-sm"
        type="button"
        title="插入图片"
        :disabled="images.length >= MAX_IMAGES || uploading"
        @click="pick"
      >
        <Icon name="imageAdd" :size="16" />
      </button>
      <span v-if="uploading" class="pick-note"><span class="mini-spinner"></span>图片上传中…</span>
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
  align-items: center;
  gap: 8px;
  margin-top: 6px;
  padding-top: 6px;
  border-top: 1px solid var(--stroke);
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
  border: 2px solid currentColor;
  border-right-color: transparent;
  animation: spin 0.7s linear infinite;
}
</style>
