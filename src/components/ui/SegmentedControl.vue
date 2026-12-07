<script setup>
import { ref, computed, watch, onMounted, onBeforeUnmount, nextTick } from 'vue'
import Icon from './Icon.vue'

const props = defineProps({
  options: { type: Array, required: true }, // [{ value, label, icon }]
  modelValue: { type: [String, Number], default: '' }
})
const emit = defineEmits(['update:modelValue'])

const root = ref(null)
const ind = ref({ x: 0, w: 0, ready: false })
const idx = computed(() =>
  Math.max(
    0,
    props.options.findIndex((o) => o.value === props.modelValue)
  )
)

function measure() {
  const el = root.value
  if (!el) return
  const btn = el.querySelectorAll('.seg-btn')[idx.value]
  if (!btn) return
  ind.value = { x: btn.offsetLeft, w: btn.offsetWidth, ready: true }
}

let ro = null
onMounted(() => {
  measure()
  ro = new ResizeObserver(measure)
  ro.observe(root.value)
})
onBeforeUnmount(() => ro && ro.disconnect())
watch(
  () => [props.modelValue, props.options.length, props.options.map((o) => o.label).join()],
  () => nextTick(measure),
  { flush: 'post' }
)
</script>

<template>
  <div ref="root" class="seg" role="tablist">
    <span v-show="ind.ready" class="seg-ind" :style="{ width: ind.w + 'px', transform: `translateX(${ind.x}px)` }" />
    <button
      v-for="o in options"
      :key="o.value"
      class="seg-btn"
      :class="{ 'is-on': o.value === modelValue }"
      :title="o.title || null"
      role="tab"
      :aria-selected="o.value === modelValue"
      type="button"
      @click="emit('update:modelValue', o.value)"
    >
      <Icon v-if="o.icon" :name="o.icon" :size="16" />
      <span v-if="o.label">{{ o.label }}</span>
    </button>
  </div>
</template>
