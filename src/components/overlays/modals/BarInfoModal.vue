<script setup>
import { computed } from 'vue'
import { forum, forumState, followForum, signForum } from '../../../stores/content.js'
import LevelBadge from '../../ui/LevelBadge.vue'
import Icon from '../../ui/Icon.vue'

const props = defineProps({ forumId: { type: String, required: true } })
const f = computed(() => forum(props.forumId))
const st = computed(() => forumState(props.forumId))
</script>

<template>
  <div v-if="f" class="modal-body">
    <div class="bi-head">
      <img :src="f.avatar" alt="" style="width: 64px; height: 64px; border-radius: 16px" />
      <div class="grow">
        <div style="display: flex; align-items: center; gap: 8px">
          <b style="font-size: var(--fs-xl)">{{ f.displayName }}</b>
          <LevelBadge :level="f.level" :title="f.title" />
        </div>
        <p class="muted" style="margin-top: 4px">{{ f.slogan }}</p>
      </div>
    </div>
    <div class="bi-stats">
      <div>
        <b class="num">{{ f.members }}</b><span>关注</span>
      </div>
      <div>
        <b class="num">{{ f.postTotal }}</b><span>帖子</span>
      </div>
      <div>
        <b class="num">{{ f.level }}</b><span>我的等级</span>
      </div>
    </div>
    <div class="pop-section" style="padding-left: 0">吧规</div>
    <ol class="bi-rules">
      <li v-for="(r, i) in f.rules" :key="i">{{ r }}</li>
    </ol>
    <div v-if="f.pinned.length" class="pop-section" style="padding-left: 0">置顶</div>
    <ul v-if="f.pinned.length" class="bi-pins">
      <li v-for="p in f.pinned" :key="p.threadId">{{ p.title }}</li>
    </ul>
  </div>
  <footer class="modal-foot">
    <button class="btn" type="button" :disabled="st.signed || st.signing" @click="signForum(f.id)">
      <Icon :name="st.signed ? 'checkCircle' : 'signIn'" :size="16" />{{ st.signed ? '今日已签到' : '签到' }}
    </button>
    <button class="btn" :class="st.followed && 'btn-soft'" type="button" @click="followForum(f.id, !st.followed)">
      <Icon :name="st.followed ? 'check' : 'plus'" :size="16" />{{ st.followed ? '已关注' : '关注' }}
    </button>
  </footer>
</template>

<style scoped>
.bi-head {
  display: flex;
  gap: 14px;
  align-items: center;
}
.muted {
  color: var(--text-2);
  font-size: var(--fs-sm);
}
.grow {
  flex: 1;
}
.bi-stats {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  margin-top: 16px;
  padding: 12px 0;
  border-radius: var(--radius-md);
  background: var(--bg-sunken);
}
.bi-stats div {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 2px;
}
.bi-stats b {
  font-size: var(--fs-lg);
}
.bi-stats span {
  font-size: var(--fs-xs);
  color: var(--text-3);
}
.bi-rules,
.bi-pins {
  margin: 0;
  padding-left: 20px;
  font-size: var(--fs-sm);
  color: var(--text-2);
  line-height: 1.8;
}
.bi-pins {
  padding-left: 16px;
  list-style: none;
}
</style>
