<script setup lang="ts">
import { computed } from 'vue'
const props = defineProps<{ text: string; query: string }>()
const parts = computed(() => {
  if (!props.query) return [props.text]
  const escaped = props.query.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  return props.text.split(new RegExp('(' + escaped + ')', 'iu'))
})
</script>
<template>
  <template v-for="(part, i) in parts" :key="i"
    ><mark v-if="i % 2">{{ part }}</mark
    ><template v-else>{{ part }}</template></template
  >
</template>
<style scoped>
mark {
  background: var(--find-bg);
  color: var(--find-text);
  border-radius: var(--radius-xs);
  scroll-margin-block: 100px;
}
mark.current {
  background: var(--accent);
  color: var(--on-accent);
  box-shadow: 0 0 0 2px var(--accent);
}
</style>
