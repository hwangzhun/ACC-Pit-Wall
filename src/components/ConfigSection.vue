<template>
  <Win11Card class="config-section">
    <template #title>
      <div class="section-heading">
        <h3>
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path :d="icons[icon]" />
          </svg>
          {{ title }}
        </h3>
        <slot name="aside" />
      </div>
    </template>
    <slot />
  </Win11Card>
</template>

<script setup lang="ts">
import { Win11Card } from './win11'

const icons = {
  server: 'M3 4h18v6H3zM3 14h18v6H3zM6 7h1m-1 10h1',
  shield: 'M12 2 3.5 5v6c0 5 4 9 8.5 11 4.5-2 8.5-6 8.5-11V5zM8 12l3 3 5-6',
  controls: 'M4 7h4m4 0h8M4 17h8m4 0h4M8 7a2 2 0 1 0 4 0 2 2 0 1 0-4 0m4 10a2 2 0 1 0 4 0 2 2 0 1 0-4 0',
  network: 'M9 3h6v5H9zM3 16h6v5H3zM15 16h6v5h-6zM12 8v4m-6 4v-4h12v4',
  visibility: 'M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12zm7 0a3 3 0 1 0 6 0 3 3 0 1 0-6 0',
  cloud: 'M7 19a5 5 0 0 1-1-9.9 6.5 6.5 0 0 1 12.6 1.6A4.2 4.2 0 0 1 18 19Z',
  clock: 'M3 12a9 9 0 1 0 18 0 9 9 0 1 0-18 0M12 7v5l3 2',
  flag: 'M5 21V4c5-4 9 4 15 0v10c-6 4-10-4-15 0',
  fuel: 'M3 21h12M5 21V4h9v17M5 10h9m0 3h2a2 2 0 0 1 2 2v2a1.5 1.5 0 0 0 3 0V9l-4-4',
  wheel: 'M2 12a10 10 0 1 0 20 0 10 10 0 1 0-20 0M3 10q9-3 18 0M3 13q7 0 7 8m11-8q-7 0-7 8M11 12h2',
  team: 'M6 8a4 4 0 1 0 8 0 4 4 0 1 0-8 0M3 20a7 6 0 0 1 14 0m0-15a3 3 0 0 1 0 6m1 4q4 1 4 5',
  gauge: 'M3 18a10 10 0 1 1 18 0H3zm9-4 5-5M6 12h1m5-5v1'
}

defineProps<{ title: string; icon: keyof typeof icons }>()
</script>

<style scoped>
.config-section {
  min-width: 0;
  margin: 0;
  padding: 18px 22px;
  border-radius: 10px;
}

.section-heading, h3 {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 10px;
}

.section-heading {
  justify-content: space-between;
  min-height: 26px;
}

h3 {
  font-size: var(--type-section);
  font-weight: var(--weight-emphasis);
}

svg {
  width: 20px;
  height: 20px;
  color: var(--config-accent);
}

@container (max-width: 620px) {
  .config-section { padding: 16px; }
}
</style>
