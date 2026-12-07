<script setup>
import { computed } from 'vue'
import Icon from '../ui/Icon.vue'
import LevelBadge from '../ui/LevelBadge.vue'
import { forumState, signForum, signAll } from '../../stores/content.js'
import { navigate } from '../../stores/workspace.js'

const props = defineProps({ forum: { type: Object, required: true } })
const st = computed(() => forumState(props.forum.id))
</script>

<template>
  <div
    class="fcard"
    role="button"
    tabindex="0"
    data-ctx="forum"
    :data-id="forum.id"
    @click="navigate({ view: 'bar', forumId: forum.id })"
    @keydown.enter="navigate({ view: 'bar', forumId: forum.id })"
  >
    <img :src="forum.avatar" alt="" draggable="false" />
    <div class="grow">
      <div class="fc-name">
        <span class="nm">{{ forum.displayName }}</span>
        <LevelBadge :level="forum.level" :show-title="false" />
      </div>
      <div class="fc-xp"><i :style="{ width: (forum.xp / forum.xpMax) * 100 + '%' }" /></div>
      <div class="fc-meta">{{ forum.title }} · {{ forum.members }} 关注</div>
    </div>
    <button
      class="btn btn-xs"
      :class="st.signed ? 'btn-success' : 'btn-soft'"
      type="button"
      :disabled="st.signed || st.signing"
      @click.stop="signForum(forum.id)"
    >
      <Icon :name="st.signed ? 'check' : 'signIn'" :size="13" />{{ st.signed ? '已签' : '签到' }}
    </button>
  </div>
</template>

<style scoped>
.nm {
  overflow: hidden;
  text-overflow: ellipsis;
}
</style>
