<template>
  <div class="deploy-form">
    <AgentPanel :configs="configs" @pull="applyPulled" />
  </div>
</template>

<script setup lang="ts">
import AgentPanel from '../components/deploy/AgentPanel.vue'
import type { AllConfigs } from '../types/configuration'
import { normalizeSettings } from '../types/defaults'

const props = defineProps<{ configs: AllConfigs }>()
const emit = defineEmits<{ 'update:configs': [configs: AllConfigs] }>()

function applyPulled(pulled: Partial<AllConfigs> | null | undefined) {
  if (pulled) {
    emit('update:configs', {
      ...props.configs,
      ...pulled,
      settings: normalizeSettings({
        ...props.configs.settings,
        ...(pulled.settings ?? {}),
      }),
    })
  }
}
</script>

<style scoped>
.deploy-form {
  container-type: inline-size;
}
</style>
