<template>
  <span class="identity" :title="name ? name + ' · ' + address : address">
    <svg class="server-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" aria-hidden="true">
      <rect x="3" y="4" width="18" height="7" rx="2" />
      <rect x="3" y="13" width="18" height="7" rx="2" />
      <path stroke-linecap="round" d="M7 7.5h.5M7 16.5h.5M15 7.5h2M15 16.5h2"/>
    </svg>
    <span class="identity-copy">
      <strong>{{ name || profile.host }}</strong>
      <span>{{ name ? address : tr('Agent 端口', 'Agent port') + ' ' + profile.port }}</span>
    </span>
    <svg v-if="checked" class="check" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
      <path d="m4 10 4 4 8-9"/>
    </svg>
  </span>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { tr, type Profile } from './agentDisplay'

const props = defineProps<{ profile: Profile; checked?: boolean }>()
const name = computed(() => props.profile.name === props.profile.host ? '' : props.profile.name)
const address = computed(() => {
  const { host, port } = props.profile
  return (host.includes(':') && !host.startsWith('[') ? '[' + host + ']' : host) + ':' + port
})
</script>

<style scoped>
.identity { display: flex; align-items: center; gap: 12px; min-width: 0; text-align: left; }
.server-icon, .check { flex: none; width: 19px; height: 19px; color: var(--win11-accent); }
.check { margin-left: auto; }
.identity-copy { display: grid; gap: 2px; min-width: 0; line-height: 1.4; }
.identity-copy > * { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
strong { font-weight: var(--weight-emphasis); }
.identity-copy span { color: var(--win11-text-secondary); font-size: var(--type-caption); font-weight: 400; font-variant-numeric: tabular-nums; }
</style>
