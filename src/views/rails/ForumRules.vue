<script setup>
import { computed } from 'vue'
import Icon from '../../components/ui/Icon.vue'
import { openModal } from '../../stores/ui'

const props = defineProps({ forum: { type: Object, required: true } })
const shown = computed(() => props.forum.rules.slice(0, 2))
function more() {
  openModal('barInfo', { forumId: props.forum.id })
}
</script>

<template>
  <section class="rp">
    <div class="rp-title">
      <span><Icon name="info" :size="16" />吧规</span
      ><button class="btn btn-ghost btn-xs" type="button" @click="more">全部</button>
    </div>
    <ol class="rules">
      <li v-for="(r, i) in shown" :key="i">{{ r }}</li>
    </ol>
  </section>
</template>

<style scoped>
.rules {
  margin: 0;
  padding-left: 18px;
  font-size: var(--fs-xs);
  color: var(--text-2);
  line-height: 1.7;
}
.rules li {
  margin: 3px 0;
}
</style>
