<script setup>
import { computed } from 'vue'
import { recentForums, touchForum } from '../../stores/content.js'
import { navigate } from '../../stores/workspace.js'

const list = computed(() => recentForums.value.slice(0, 10))
function go(id) {
  touchForum(id)
  navigate({ view: 'bar', forumId: id })
}
</script>

<template>
  <section class="rp">
    <div class="rp-title"><span>快速切吧</span></div>
    <div class="grid">
      <button v-for="f in list" :key="f.id" class="cell" type="button" :title="f.displayName" @click="go(f.id)">
        <img :src="f.avatar" alt="" draggable="false" />
        <span>{{ f.displayName.replace('吧', '') }}</span>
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
