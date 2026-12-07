<script setup>
import { computed } from 'vue'
import { FLUENT_ICONS } from '../../lib/icons.generated.js'

const props = defineProps({
  name: { type: String, required: true },
  size: { type: [Number, String], default: 18 }
})

const icon = computed(() => FLUENT_ICONS[props.name] || FLUENT_ICONS.info)
const dim = computed(() => (typeof props.size === 'number' ? `${props.size}px` : props.size))
</script>

<template>
  <svg
    class="icon"
    :width="dim"
    :height="dim"
    :viewBox="`0 0 ${icon.w} ${icon.h}`"
    fill="currentColor"
    aria-hidden="true"
    v-html="icon.body"
  />
</template>
