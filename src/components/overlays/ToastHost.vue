<script setup>
import Icon from '../ui/Icon.vue'
import { ui } from '../../stores/ui'
</script>

<template>
  <Teleport to="body">
    <TransitionGroup name="toast" tag="div" class="toasts">
      <div v-for="t in ui.toasts" :key="t.id" class="toast">
        <Icon :name="t.icon" :size="16" />
        <span>{{ t.text }}</span>
      </div>
    </TransitionGroup>
  </Teleport>
</template>
