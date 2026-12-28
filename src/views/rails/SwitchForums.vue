<script setup lang="ts">
import { computed } from 'vue'
import { t } from '../../lib/i18n.ts'
import { library, touchForum } from '../../stores/library'
import { navigate } from '../../stores/workspace.ts'
import type { ForumRef } from '../../stores/library'

const list = computed(() => library.recent.slice(0, 10))

function go(forum: ForumRef) {
  touchForum(forum)
  navigate({ view: 'bar', forumId: forum.id })
}
</script>

<template>
  <section class="rp">
    <div class="rp-title">
      <span>{{ t('快速切吧', 'Switch forum') }}</span>
    </div>
    <div class="grid">
      <button v-for="f in list" :key="f.id" class="cell" type="button" :title="f.name" @click="go(f)">
        <img :src="f.avatar" alt="" draggable="false" />
        <span>{{ f.name.replace('吧', '') }}</span>
      </button>
    </div>
  </section>
</template>

<style scoped>
.grid {
  display: grid;
  grid-template-columns: repeat(5, 1fr);
  gap: 6px 2px;
  padding-bottom: 6px;
}
.cell {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 5px;
  padding: 4px 0;
  border-radius: var(--radius-sm);
  min-width: 0;
}
.cell:hover {
  background: var(--bg-subtle-hover);
}
.cell img {
  width: 34px;
  height: 34px;
  border-radius: 11px;
}
.cell span {
  font-size: 10px;
  color: var(--text-3);
  max-width: 100%;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
</style>
