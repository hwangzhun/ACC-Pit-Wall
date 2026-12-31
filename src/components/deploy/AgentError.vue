<script setup lang="ts">
import { Win11Alert } from '../win11'
import { message } from '../../composables/agentSession'
import { currentLanguage } from '../../i18n'
import { tr } from './agentDisplay'

defineProps<{ error: string }>()
</script>

<template>
  <div v-if="error" role="alert" class="space-y-2">
    <Win11Alert type="error" :title="message(error, currentLanguage === 'zh')" />
    <details class="text-xs text-win11-text-secondary">
      <summary class="cursor-pointer">{{ tr('技术信息', 'Technical details') }}</summary>
      <code class="select-text">{{ error }}</code>
    </details>
  </div>
</template>
