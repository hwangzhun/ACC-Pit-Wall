<template>
  <div class="range-control" :style="{ '--fill': fillWidth, '--color': color }">
    <span v-if="showValue" class="range-header">
      <span>{{ label }}</span>
      <output>{{ modelValue }}{{ unit }}</output>
    </span>
    <input
      type="range"
      :min="min"
      :max="max"
      :step="step"
      :value="modelValue"
      :disabled="disabled"
      :aria-label="label"
      @input="emit('update:modelValue', ($event.target as HTMLInputElement).valueAsNumber)"
      @change="emit('change', ($event.target as HTMLInputElement).valueAsNumber)"
    />
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'

const props = withDefaults(defineProps<{
  modelValue?: number
  min?: number
  max?: number
  step?: number
  label?: string
  showValue?: boolean
  unit?: string
  disabled?: boolean
  color?: string
}>(), {
  modelValue: 0,
  min: 0,
  max: 100,
  step: 1,
  showValue: true,
  color: 'var(--win11-accent)'
})

const emit = defineEmits<{
  'update:modelValue': [value: number]
  'change': [value: number]
}>()

const fillWidth = computed(() => {
  const ratio = (props.modelValue - props.min) / (props.max - props.min)
  return Math.min(100, Math.max(0, ratio * 100)) + '%'
})
</script>

<style scoped>
.range-control {
  display: grid;
  gap: 6px;
  min-width: 0;
}

.range-header {
  display: flex;
  justify-content: space-between;
  gap: 10px;
  font-weight: 500;
}

output {
  font-variant-numeric: tabular-nums;
  color: var(--config-accent, var(--win11-text));
  font-weight: var(--weight-emphasis);
}

input {
  width: 100%;
  height: 24px;
  cursor: pointer;
  accent-color: var(--color);
}

@supports selector(input::-webkit-slider-thumb) {
  input {
    appearance: none;
    background: transparent;
  }
  input::-webkit-slider-runnable-track {
    height: 5px;
    border-radius: 5px;
    background: linear-gradient(to right, var(--color) var(--fill), var(--win11-control-hover-bg) var(--fill));
  }
  input::-webkit-slider-thumb {
    appearance: none;
    width: 16px;
    height: 16px;
    margin-top: -5.5px;
    border: 3px solid white;
    background: var(--color);
    box-shadow: 0 1px 4px #0004;
    border-radius: 50%;
  }
}
</style>
