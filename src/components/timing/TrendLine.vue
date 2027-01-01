<script setup lang="ts">
import { computed } from 'vue'
import type { Split } from './model'
const props = defineProps<{ series: Split[][]; labels: string[]; unit: string }>()
const numbers = computed(() => props.series.flat().filter((n): n is number => n != null))
const bounds = computed(() => [Math.min(...numbers.value), Math.max(...numbers.value)])
const paths = computed(() =>
  props.series.map((values) => {
    const [min, max] = bounds.value
    return values
      .map((v, i) =>
        v == null
          ? ''
          : (i === 0 || values[i - 1] == null ? 'M' : 'L') +
            (i * 300) / Math.max(1, values.length - 1) +
            ' ' +
            (max === min ? 36 : 68 - ((v - min) / (max - min)) * 62)
      )
      .join(' ')
  })
)
</script>
<template>
  <div class="trend">
    <div>
      <span v-for="(label, i) in labels" :key="label" :style="{ color: i ? 'var(--green)' : 'var(--blue)' }"
        >● {{ label }}
      </span>
    </div>
    <template v-if="numbers.length > 1">
      <svg viewBox="0 0 300 74" preserveAspectRatio="none" role="img" :aria-label="labels.join(' / ')">
        <path
          v-for="(d, i) in paths"
          :key="i"
          :d="d"
          fill="none"
          :stroke="i ? 'var(--green)' : 'var(--blue)'"
          stroke-width="2"
          vector-effect="non-scaling-stroke"
        />
      </svg>
      <small>{{ bounds[0].toFixed(1) }}–{{ bounds[1].toFixed(1) }} {{ unit }}</small>
    </template>
    <span v-else>—</span>
  </div>
</template>
<style scoped>
.trend {
  min-width: 0;
  font-size: 12px;
  display: grid;
  gap: 5px;
}
.trend svg {
  width: 100%;
  height: 66px;
  background: repeating-linear-gradient(transparent 0 21px, var(--win11-border) 21px 22px);
}
</style>
