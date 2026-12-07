<script setup>
import Icon from './Icon.vue'

defineProps({
  icon: { type: String, required: true },
  size: { type: Number, default: 18 },
  btnSize: { type: String, default: 'md' }, // md | sm
  title: { type: String, default: '' },
  active: { type: Boolean, default: false },
  disabled: { type: Boolean, default: false }
})
defineEmits(['click'])
</script>

<template>
  <button
    class="icon-btn"
    :class="[btnSize === 'sm' && 'icon-btn-sm', active && 'is-active']"
    :title="title || null"
    :aria-label="title || null"
    :disabled="disabled"
    type="button"
    @click="$emit('click', $event)"
  >
    <Icon :name="icon" :size="size" />
  </button>
</template>
