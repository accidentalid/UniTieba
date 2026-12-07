<script setup>
import { computed } from 'vue'
import LevelBadge from '../../components/ui/LevelBadge.vue'
import { forumState, signForum } from '../../stores/content.js'

const props = defineProps({ forum: { type: Object, required: true } })
const st = computed(() => forumState(props.forum.id))
</script>

<template>
  <section class="rp">
    <div class="rp-title"><span>我的吧等级</span><LevelBadge :level="forum.level" :title="forum.title" /></div>
    <div class="xp"><i :style="{ width: (forum.xp / forum.xpMax) * 100 + '%' }" /></div>
    <div class="xp-text num">{{ forum.xp }} / {{ forum.xpMax }} 经验</div>
    <div class="rows">
      <div class="row">
        <span>本吧等级</span><b class="num">Lv{{ forum.level }}</b>
      </div>
      <div class="row">
        <span>连续签到</span><b class="num">{{ st.signed ? '8 天' : '7 天' }}</b>
      </div>
      <div class="row">
        <span>本吧帖子</span><b class="num">{{ forum.postTotal }}</b>
      </div>
    </div>
    <button
      class="btn btn-sm sign"
      :class="st.signed && 'btn-success'"
      type="button"
      :disabled="st.signed || st.signing"
      @click="signForum(forum.id)"
    >
      {{ st.signed ? '今日已签到' : '签到 +8 经验' }}
    </button>
  </section>
</template>

<style scoped>
.xp {
  margin: 8px 0 4px;
  height: 5px;
  border-radius: 3px;
  background: var(--bg-subtle);
  overflow: hidden;
}
.xp i {
  display: block;
  height: 100%;
  background: var(--accent);
  border-radius: 3px;
}
.xp-text {
  font-size: var(--fs-2xs);
  color: var(--text-3);
}
.rows {
  margin: 10px 0;
  display: flex;
  flex-direction: column;
}
.row {
  display: flex;
  justify-content: space-between;
  padding: 5px 0;
  font-size: var(--fs-xs);
  color: var(--text-3);
}
.row b {
  color: var(--text-1);
  font-weight: 600;
}
.sign {
  width: 100%;
  margin-bottom: 6px;
}
</style>
