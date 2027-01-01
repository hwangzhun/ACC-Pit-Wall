<template>
  <Teleport to="body">
    <Transition name="dialog" @before-enter="activate" @before-leave="deactivate" @after-leave="emit('closed')">
      <div v-if="visible" class="win11-dialog-overlay" :style="{ zIndex }" @click.self="handleOverlayClick">
        <div
          ref="panel"
          class="win11-dialog"
          role="dialog"
          aria-modal="true"
          :aria-label="title"
          tabindex="-1"
          :style="{ width }"
          @keydown="keyDown"
        >
          <div v-if="$slots.header || title" class="win11-dialog-header">
            <slot name="header">
              <h3 class="win11-dialog-title">{{ title }}</h3>
            </slot>
            <button
              v-if="showClose"
              class="win11-dialog-close"
              :aria-label="t('common.close')"
              @click="handleClose"
            >
              <svg class="w-5 h-5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                <path
                  stroke-linecap="round"
                  stroke-linejoin="round"
                  stroke-width="2"
                  d="M6 18L18 6M6 6l12 12"
                />
              </svg>
            </button>
          </div>
          <div class="win11-dialog-body">
            <component v-if="dialogHelp" :is="dialogHelp" :title="title" />
            <slot />
          </div>
          <div v-if="$slots.footer" class="win11-dialog-footer">
            <slot name="footer" />
          </div>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>

<script setup lang="ts">
import { computed, ref, watch, nextTick, onBeforeUnmount, inject, type Component } from 'vue'
import { t } from '../../i18n'

const dialogHelp = inject<Component | null>('dialogHelp', null)

const props = withDefaults(
  defineProps<{
    /** 兼容旧用法 `v-model`（modelValue） */
    modelValue?: boolean
    visible?: boolean
    title?: string
    width?: string
    /** 遮罩与弹窗栈层级，嵌套子弹窗应大于主弹窗 */
    zIndex?: number
    showClose?: boolean
    closeOnClickModal?: boolean
    closeOnPressEscape?: boolean
  }>(),
  {
    width: '500px',
    zIndex: 2000,
    showClose: true,
    closeOnClickModal: true,
    closeOnPressEscape: true,
  },
)

const emit = defineEmits<{
  'update:modelValue': [value: boolean]
  'update:visible': [value: boolean]
  open: []
  close: []
  closed: []
}>()

const visible = computed(() => props.modelValue || props.visible)
const panel = ref<HTMLElement>()
let previous: HTMLElement | null = null
function activate(element: Element) {
  element.removeAttribute('inert')
}
function deactivate(element: Element) {
  element.setAttribute('inert', '')
}
function handleClose() {
  emit('update:modelValue', false)
  emit('update:visible', false)
  emit('close')
}
function handleOverlayClick() {
  if (props.closeOnClickModal) handleClose()
}
function keyDown(event: KeyboardEvent) {
  if (event.defaultPrevented || event.isComposing) return
  if (event.key === 'Escape') {
    event.stopPropagation()
    if (props.closeOnPressEscape) handleClose()
  }
  if (event.key !== 'Tab' || !panel.value) return
  const focusable = Array.from(
    panel.value.querySelectorAll<HTMLElement>('button, input, select, textarea, a[href], summary, [tabindex]'),
  ).filter((el) => el.tabIndex >= 0 && !el.matches(':disabled') && el.getClientRects().length)
  const first = focusable[0],
    last = focusable[focusable.length - 1]
  if (
    !first ||
    document.activeElement === panel.value ||
    document.activeElement === (event.shiftKey ? first : last)
  ) {
    event.preventDefault()
    if (first) (event.shiftKey ? last : first).focus()
  }
}
function restoreFocus() {
  if (
    previous?.isConnected &&
    (panel.value?.contains(document.activeElement) || document.activeElement === document.body)
  )
    previous.focus({ preventScroll: true })
  previous = null
}
watch(
  visible,
  async (open) => {
    if (!open) return restoreFocus()
    previous = document.activeElement as HTMLElement
    emit('open')
    await nextTick()
    if (visible.value && panel.value && !panel.value.contains(document.activeElement))
      (panel.value.querySelector<HTMLElement>('[data-initial-focus]') || panel.value).focus({
        preventScroll: true,
      })
  },
  { immediate: true },
)
onBeforeUnmount(restoreFocus)
</script>

<style scoped>
.win11-dialog-overlay {
  position: fixed;
  inset: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  background: var(--win11-overlay-scrim);
  backdrop-filter: blur(4px);
}

.win11-dialog {
  max-width: calc(100vw - 32px);
  max-height: min(90vh, calc(100vh - 32px));
  outline: none;
  font-family: 'Segoe UI Variable', 'Segoe UI', system-ui, sans-serif;
  font-size: var(--type-body);
  color: var(--win11-text);
  display: flex;
  flex-direction: column;
  background: var(--win11-surface);
  border: 1px solid var(--win11-border);
  border-radius: 12px;
  box-shadow: var(--win11-shadow-dialog);
  overflow: hidden;
}

.win11-dialog-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 16px 20px;
  border-bottom: 1px solid var(--win11-border);
  flex-shrink: 0;
}

.win11-dialog-title {
  margin: 0;
  font-size: var(--type-section);
  font-weight: var(--weight-emphasis);
  color: var(--win11-text);
}

.win11-dialog-close {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 32px;
  height: 32px;
  padding: 0;
  background: transparent;
  border: none;
  border-radius: 6px;
  color: var(--win11-icon);
  cursor: pointer;
  transition: all 0.15s;
}

.win11-dialog-close:hover {
  background: var(--win11-control-hover-bg);
  color: var(--win11-text);
}

.win11-dialog-body {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  overscroll-behavior: contain;
  padding: 20px;
  color: var(--win11-text);
}

.win11-dialog-footer {
  display: flex;
  align-items: center;
  justify-content: flex-end;
  flex-wrap: wrap;
  gap: 10px;
  background: var(--win11-bg);
  padding: 14px 20px;
  border-top: 1px solid var(--win11-border);
  flex-shrink: 0;
}

.dialog-enter-active,
.dialog-leave-active {
  transition: opacity 0.2s ease;
}

.dialog-enter-active .win11-dialog,
.dialog-leave-active .win11-dialog {
  transition:
    transform 0.2s ease,
    opacity 0.2s ease;
}

.dialog-enter-from,
.dialog-leave-to {
  opacity: 0;
}

.dialog-enter-from .win11-dialog,
.dialog-leave-to .win11-dialog {
  transform: scale(0.95);
  opacity: 0;
}
</style>
