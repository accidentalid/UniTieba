<script setup lang="ts">
import Icon from './Icon.vue'
const query = defineModel<string>({ required: true })
defineProps<{ placeholder: string }>()
</script>
<template>
  <label class="input list-filter">
    <Icon name="search" :size="15" />
    <input
      v-model="query"
      type="search"
      :placeholder="placeholder"
      :aria-label="placeholder"
      maxlength="120"
      @keydown.esc.stop="query = ''"
    />
  </label>
</template>
<style scoped>
.list-filter {
  width: 205px;
  max-width: 100%;
  min-width: 0;
  height: 32px;
  font-size: var(--fs-sm);
}
.list-filter input {
  min-width: 0;
  width: 100%;
}
</style>
