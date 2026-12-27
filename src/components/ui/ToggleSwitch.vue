<script setup>
defineProps({ modelValue: { type: Boolean, default: false }, disabled: { type: Boolean, default: false } })
const emit = defineEmits(['update:modelValue'])
</script>

<template>
  <label class="switch" :class="{ 'is-on': modelValue, 'is-disabled': disabled }">
    <input
      type="checkbox"
      :aria-label="$attrs['aria-label']"
      :checked="modelValue"
      :disabled="disabled"
      @change="emit('update:modelValue', $event.target.checked)"
    />
    <span class="switch-track"><span class="switch-knob" /></span>
  </label>
</template>

<style scoped>
.switch {
  display: inline-block;
  flex-shrink: 0;
  cursor: pointer;
}
.switch.is-disabled {
  opacity: 0.45;
  cursor: default;
}
.switch input {
  position: absolute;
  opacity: 0;
  width: 0;
  height: 0;
}
.switch-track {
  display: block;
  position: relative;
  width: 40px;
  height: 22px;
  border-radius: var(--radius-pill);
  background: var(--bg-subtle-hover);
  box-shadow: inset 0 0 0 1px var(--stroke-strong);
  transition:
    background var(--dur-2) var(--ease-out),
    box-shadow var(--dur-2);
}
.switch.is-on .switch-track {
  background: var(--accent);
  box-shadow: inset 0 0 0 1px transparent;
}
.switch-knob {
  position: absolute;
  top: 3px;
  left: 3px;
  width: 16px;
  height: 16px;
  border-radius: 50%;
  background: #fff;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.25);
  transition: transform var(--dur-2) var(--ease-spring);
}
.switch.is-on .switch-knob {
  transform: translateX(18px);
}
.switch input:focus-visible + .switch-track {
  box-shadow:
    inset 0 0 0 1px var(--accent),
    0 0 0 3px var(--accent-ring);
}
</style>
