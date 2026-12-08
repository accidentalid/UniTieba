<script setup lang="ts">
/* 头像 / 吧头像：地址为空时用首字占位，加载失败也退回首字，不留裂图。 */
import { computed, ref, watch } from 'vue'

const props = defineProps({
  src: { type: String, default: '' },
  /** 占位符取它的第一个字。 */
  name: { type: String, default: '' },
  /** 边长（px）。 */
  size: { type: Number, required: true },
  /** 圆角半径（px）；正圆传 size / 2。 */
  radius: { type: Number, default: 0 }
})

const failed = ref(false)
watch(
  () => props.src,
  () => (failed.value = false)
)

const show = computed(() => !!props.src && !failed.value)
const initial = computed(() => (props.name || '?').trim().slice(0, 1))
</script>

<template>
  <span
    class="av"
    :style="{
      width: `${size}px`,
      height: `${size}px`,
      borderRadius: `${radius}px`,
      fontSize: `${Math.round(size * 0.45)}px`
    }"
  >
    <img v-if="show" :src="src" alt="" draggable="false" @error="failed = true" />
    <span v-else class="ph" aria-hidden="true">{{ initial }}</span>
  </span>
</template>

<style scoped>
.av {
  display: inline-block;
  flex-shrink: 0;
  overflow: hidden;
  vertical-align: middle;
  background: var(--bg-subtle);
}
.av img {
  display: block;
  width: 100%;
  height: 100%;
  object-fit: cover;
}
.ph {
  display: grid;
  place-items: center;
  width: 100%;
  height: 100%;
  color: var(--text-3);
  font-weight: 600;
  line-height: 1;
  user-select: none;
}
</style>
