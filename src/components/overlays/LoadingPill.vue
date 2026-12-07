<script setup>
import { ui } from '../../stores/ui'
</script>

<template>
  <Teleport to="body">
    <Transition name="fade">
      <div v-if="ui.loading" class="loading-pill">
        <span class="spinner" />
        <span>{{ ui.loadingText }}</span>
      </div>
    </Transition>
  </Teleport>
</template>
