<script setup lang="ts">
import { computed } from 'vue'
import Icon from '../ui/Icon.vue'
import { tabTitle, tabIcon, type Tab } from '../../stores/workspace.ts'
const props = defineProps<{ tab: Tab }>()
const icon = computed(() => tabIcon(props.tab))
</script>
<template>
  <img
    v-if="icon.kind === 'forum'"
    class="avatar"
    :src="icon.avatar"
    style="width: 16px; height: 16px; border-radius: 4px"
    alt=""
  />
  <Icon v-else :name="icon.name" :size="16" class="muted" />
  <span class="grow">{{ tabTitle(tab) }}</span>
</template>
