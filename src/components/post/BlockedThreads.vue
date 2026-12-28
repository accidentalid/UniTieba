<script setup lang="ts">
import { t } from '../../lib/i18n.ts'
import { navigate } from '../../stores/workspace.ts'

defineProps<{ count: number; hasMore: boolean }>()
defineEmits<{ more: [] }>()
</script>

<template>
  <div class="blocked-threads">
    <span role="status">{{
      t(
        `已加载的 ${count} 条帖子均被关键词屏蔽`,
        count === 1
          ? 'The only thread loaded was hidden by a keyword filter.'
          : `Keyword filters hid all ${count} loaded threads.`
      )
    }}</span>
    <button v-if="hasMore" class="btn btn-sm" type="button" @click="$emit('more')">
      {{ t('继续加载', 'Load more') }}
    </button>
    <button class="btn btn-ghost btn-sm" type="button" @click="navigate({ view: 'settings', section: 'block' })">
      {{ t('调整屏蔽规则', 'Edit keyword filters') }}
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
