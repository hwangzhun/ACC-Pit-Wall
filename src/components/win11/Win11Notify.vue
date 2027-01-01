<template>
  <Teleport to="body">
    <div class="win11-notify-container">
      <TransitionGroup name="notify">
        <div
          v-for="notification in notifications"
          :key="notification.id"
          class="win11-notify"
          :class="`win11-notify--${notification.type}`"
          :role="notification.type === 'error' ? 'alert' : 'status'"
        >
          <div class="win11-notify-icon">
            <svg v-if="notification.type === 'success'" class="w-5 h-5" viewBox="0 0 24 24" fill="none" stroke="currentColor">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M5 13l4 4L19 7" />
            </svg>
            <svg v-else-if="notification.type === 'error'" class="w-5 h-5" viewBox="0 0 24 24" fill="none" stroke="currentColor">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" />
            </svg>
            <svg v-else-if="notification.type === 'warning'" class="w-5 h-5" viewBox="0 0 24 24" fill="none" stroke="currentColor">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-3L13.732 4c-.77-1.333-2.694-1.333-3.464 0L3.34 16c-.77 1.333.192 3 1.732 3z" />
            </svg>
            <svg v-else class="w-5 h-5" viewBox="0 0 24 24" fill="none" stroke="currentColor">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M13 16h-1v-4h-1m1-4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
            </svg>
          </div>
          <span class="win11-notify-message">{{ notification.message }}</span>
          <button class="win11-notify-close" :aria-label="t('common.close')" @click="remove(notification.id)">
            <svg class="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" />
            </svg>
          </button>
        </div>
      </TransitionGroup>
    </div>
  </Teleport>
</template>

<script setup lang="ts">
import { t } from '../../i18n'
import notify from './notify'

const { notifications, remove } = notify
</script>

<style scoped>
.win11-notify-container {
  position: fixed;
  inset: auto 16px 60px;
  z-index: 9999;
  display: grid;
  justify-items: center;
  gap: 8px;
  pointer-events: none;
}
.win11-notify {
  display: flex;
  align-items: center;
  gap: 10px;
  max-width: min(480px, 100%);
  padding: 9px 10px 9px 14px;
  background: var(--win11-surface);
  border: 1px solid var(--win11-border);
  border-radius: 12px;
  box-shadow: var(--win11-shadow-notify);
  pointer-events: auto;
}
.win11-notify--success { --tone: rgb(var(--win11-connected-rgb)); }
.win11-notify--error { --tone: rgb(var(--win11-error-text-rgb)); }
.win11-notify--warning { --tone: rgb(var(--win11-warning-text-rgb)); }
.win11-notify--info { --tone: var(--win11-accent); }
.win11-notify-icon {
  display: grid;
  place-items: center;
  flex: none;
  width: 24px;
  height: 24px;
  border-radius: 50%;
  background: color-mix(in srgb, var(--tone) 12%, transparent);
  color: color-mix(in srgb, var(--tone) 83%, var(--win11-text));
}
.win11-notify-icon svg { width: 16px; height: 16px; }
.win11-notify-message {
  overflow-wrap: anywhere;
  font-size: var(--type-body);
  color: var(--win11-text);
  line-height: 1.5;
}

.win11-notify-close {
  flex-shrink: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  width: 24px;
  height: 24px;
  padding: 0;
  background: transparent;
  border: none;
  border-radius: 4px;
  color: var(--win11-icon);
  cursor: pointer;
  transition: all 0.15s;
}

.win11-notify-close:hover {
  background: var(--win11-control-hover-bg);
  color: var(--win11-text);
}

@media (prefers-reduced-motion: no-preference) {
  .notify-enter-active, .notify-leave-active, .notify-move {
    transition: opacity .16s ease, transform .18s ease;
  }
  .notify-enter-from, .notify-leave-to {
    transform: translateY(8px);
    opacity: 0;
  }
}
</style>
