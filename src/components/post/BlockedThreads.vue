<script setup lang="ts">
import { navigate } from '../../stores/workspace.ts'

defineProps<{ count: number; hasMore: boolean }>()
defineEmits<{ more: [] }>()
</script>

<template>
  <div class="blocked-threads">
    <span role="status">已加载的 {{ count }} 条帖子均被关键词屏蔽</span>
    <button v-if="hasMore" class="btn btn-sm" type="button" @click="$emit('more')">继续加载</button>
    <button class="btn btn-ghost btn-sm" type="button" @click="navigate({ view: 'settings', section: 'block' })">
      调整屏蔽规则
    </button>
  </div>
</template>

<style scoped>
.blocked-threads {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: center;
  gap: 8px;
  padding: 24px 0;
  font-size: var(--fs-sm);
  color: var(--text-2);
}
</style>
