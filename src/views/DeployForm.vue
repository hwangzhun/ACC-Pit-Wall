<template>
  <div class="deploy-form">
    <AgentPanel :configs="configs" @pull="applyPulled" @fix-rules="emit('fixRules', $event)" />
  </div>
</template>

<script setup lang="ts">
import AgentPanel from '../components/deploy/AgentPanel.vue'
import type { AllConfigs } from '../types/configuration'

defineProps<{ configs: AllConfigs }>()
const emit = defineEmits<{ fixRules: [tab: keyof AllConfigs]; 'update:configs': [configs: AllConfigs] }>()

function applyPulled(pulled: AllConfigs) {
  emit('update:configs',pulled)
}
</script>

<style scoped>
.deploy-form {
  container-type: inline-size;
  max-width: 1320px;
  margin-inline: auto;
}
</style>
