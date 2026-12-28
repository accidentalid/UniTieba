<script setup lang="ts">
import { t } from '../../lib/i18n.ts'
/* 列表底部的加载哨兵：滚进可视区自动加载下一页，失败时给重试，到底后收尾。
   相交只触发一次，要等状态变化（上一页加载完 / 重试）才重新武装。 */
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'

const props = defineProps({
  state: { type: String, default: 'more' } // more | loading | error | end
})
const emit = defineEmits<{ more: []; retry: [] }>()

const root = ref<HTMLElement | null>(null)
let observer: IntersectionObserver | null = null

function arm(): void {
  if (!observer || !root.value) return
  observer.unobserve(root.value)
  observer.observe(root.value)
}

onMounted(() => {
  observer = new IntersectionObserver((entries) => {
    if (entries.some((entry) => entry.isIntersecting) && props.state === 'more') emit('more')
  })
  arm()
})
watch(() => props.state, arm)
onBeforeUnmount(() => observer?.disconnect())
</script>

<template>
  <div ref="root" class="load-more">
    <span v-if="state === 'loading'" class="lm-row"><span class="spinner"></span>{{ t('加载中…', 'Loading…') }}</span>
    <div v-else-if="state === 'error'" class="lm-row lm-error">
      <slot name="error">{{ t('加载失败', 'Could not load') }}</slot>
      <button class="btn btn-ghost btn-xs" type="button" @click="emit('retry')">{{ t('重试', 'Retry') }}</button>
    </div>
    <span v-else-if="state === 'end'" class="lm-end">{{ t('— 已经到底啦 —', '— End of list —') }}</span>
    <button v-else class="btn btn-ghost btn-sm" type="button" @click="emit('more')">
      {{ t('加载更多', 'Load more') }}
    </button>
  </div>
</template>

<style scoped>
.load-more {
  display: flex;
  justify-content: center;
  padding: 18px 0 28px;
  font-size: var(--fs-xs);
  color: var(--text-3);
}
.lm-row {
  display: inline-flex;
  align-items: center;
  gap: 8px;
}
.lm-row .spinner {
  width: 14px;
  height: 14px;
}
.lm-error {
  gap: 10px;
  color: var(--text-2);
}
.lm-end {
  color: var(--text-4);
}
</style>
