<template>
  <div class="config-toggle" :class="{ muted: disabled }">
    <label :for="id">
      {{ label }}
      <span>{{ description }}</span>
    </label>
    <Win11Toggle
      :id="id"
      :model-value="modelValue"
      :disabled="disabled"
      @update:model-value="emit('update:modelValue', $event)"
    />
  </div>
</template>

<script setup lang="ts">
import { useId } from 'vue'
import { Win11Toggle } from './win11'

const id = useId()
defineProps<{ label: string; description: string; modelValue: number | boolean; disabled?: boolean }>()
const emit = defineEmits<{ 'update:modelValue': [value: number] }>()
</script>

<style scoped>
.config-toggle {
  display: flex;
  align-items: center;
  gap: 16px;
  border-top: 1px solid var(--win11-border);
}
label {
  flex: 1;
  padding: 10px 0;
  cursor: pointer;
  font-weight: 500;
}
span {
  display: block;
  color: var(--win11-text-secondary);
  margin-top: 3px;
  font-size: var(--type-caption);
  font-weight: var(--weight-regular);
}
.config-toggle :deep([aria-checked="false"] .win11-toggle-track) {
  background: color-mix(in srgb, var(--win11-text-secondary) 45%, var(--win11-surface));
}
.config-toggle :deep([aria-checked="false"] .win11-toggle-thumb) { transform: translateX(2px); }
.config-toggle :deep([aria-checked="true"] .win11-toggle-thumb) { transform: translateX(22px); }
.muted label { color: var(--win11-text-secondary); cursor: default; }
.muted :deep(button) { opacity: .55; cursor: not-allowed; }
</style>
