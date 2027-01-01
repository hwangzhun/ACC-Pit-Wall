<script setup lang="ts">
import { t } from '../../i18n'
import { confirmation as request, answer } from './notify'
import Win11Button from './Win11Button.vue'
import Win11Dialog from './Win11Dialog.vue'
</script>

<template>
  <Win11Dialog
    :model-value="!!request"
    :title="request?.title"
    width="462px"
    :z-index="5000"
    :close-on-click-modal="false"
    @close="answer(false)"
  >
    <div v-if="request" class="confirm-copy" :class="request.type || 'info'">
      <svg
        width="22"
        height="22"
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        stroke-width="1.7"
        aria-hidden="true"
      >
        <circle cx="12" cy="12" r="9.5" />
        <path d="M12 7v6m0 3v1" stroke-linecap="round" />
      </svg>
      <p>{{ request.message }}</p>
    </div>
    <template #footer>
      <Win11Button variant="secondary" data-initial-focus @click="answer(false)">{{
        request?.cancelText || t('common.cancel')
      }}</Win11Button>
      <Win11Button
        class="confirm-accept"
        :variant="request?.type === 'error' ? 'danger' : 'primary'"
        @click="answer(true)"
      >
        {{ request?.confirmText || t('common.confirm') }}
      </Win11Button>
    </template>
  </Win11Dialog>
</template>

<style scoped>
.confirm-copy {
  display: flex;
  align-items: flex-start;
  gap: 12px;
  line-height: 1.65;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
}
.confirm-copy svg {
  flex: none;
  color: var(--win11-accent);
}
.warning svg {
  color: rgb(var(--win11-warning-text-rgb));
}
.error svg {
  color: var(--win11-danger, #d54b4b);
}
</style>
