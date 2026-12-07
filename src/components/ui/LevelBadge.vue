<script setup>
import { computed } from 'vue'
import { levelTier } from '../../lib/assets.js'

const props = defineProps({
  level: { type: [Number, String], default: 0 },
  title: { type: String, default: '' },
  showTitle: { type: Boolean, default: true }
})
const tier = computed(() => levelTier(Number(props.level) || 0))
</script>

<template>
  <span class="badge badge-lv" :class="tier">
    <span class="lv-prefix">Lv</span>{{ level }}<span v-if="title && showTitle" class="lv-title">{{ title }}</span>
  </span>
</template>
