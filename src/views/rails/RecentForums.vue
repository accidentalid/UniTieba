<script setup>
import { computed } from 'vue'
import Icon from '../../components/ui/Icon.vue'
import { recentForums, forumState, signAll, unsignedCount, touchForum } from '../../stores/content.js'
import { navigate, navTo } from '../../stores/workspace.js'

const list = computed(() => recentForums.value.slice(0, 8))
function go(id) {
  touchForum(id)
  navigate({ view: 'bar', forumId: id })
}
</script>

<template>
  <section class="rp">
    <div class="rp-title">
      <span>常逛的吧</span>
      <button v-if="unsignedCount" class="btn btn-ghost btn-xs" type="button" @click="signAll()">
        <Icon name="signIn" :size="14" />一键签到 {{ unsignedCount }}
      </button>
    </div>
    <button v-for="f in list" :key="f.id" class="rp-item" type="button" @click="go(f.id)">
      <img class="avatar" :src="f.avatar" alt="" style="width: 28px; height: 28px; border-radius: 9px" />
      <span class="grow">{{ f.displayName }}</span>
      <span v-if="forumState(f.id).signed" class="signed"><Icon name="check" :size="12" />已签</span>
      <span v-else class="muted">Lv{{ f.level }}</span>
    </button>
    <button class="rp-item more" type="button" @click="navTo('forums')">
      <Icon name="chevronRight" :size="14" />全部贴吧
    </button>
  </section>
</template>

<style scoped>
.signed {
  display: inline-flex;
  align-items: center;
  gap: 2px;
  font-size: var(--fs-2xs);
  color: var(--success);
  flex-shrink: 0;
}
.more {
  color: var(--text-3);
  font-size: var(--fs-xs);
  padding-top: 9px;
  border-top: 1px solid var(--stroke);
  margin-top: 4px;
}
.more:hover {
  color: var(--accent);
}
</style>
