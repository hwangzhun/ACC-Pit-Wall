<template>
  <section class="preset-workspace">
    <header>
      <span>{{ t('preset.currentPresetBanner') }}</span>
      <span v-if="isDirty || activePresetName" class="status" :class="{ dirty: isDirty }">
        {{ isDirty ? t('preset.modified') : t('preset.inUse') }}
      </span>
    </header>

    <Win11Select
      v-if="presets.length"
      class="quick-switch"
      :model-value="activePresetName || ''"
      :options="options"
      :disabled="busy"
      filterable
      @change="handleSelect"
    >
      <template #trigger>
        <span class="preset-info" :title="displayName">
          <strong>{{ displayName }}</strong>
          <span>{{ presetMeta(activePreset) || t('preset.quickSwitchPlaceholder') }}</span>
        </span>
      </template>
    </Win11Select>
    <div v-else class="preset-info">
      <strong>{{ displayName }}</strong>
      <span>{{ t('preset.quickHint') }}</span>
    </div>

    <div class="workspace-actions">
      <Win11Button
        v-if="activePresetName"
        variant="primary"
        :disabled="!isDirty"
        :loading="busy"
        @click="$emit('save-active')"
      >
        {{ t('preset.saveChanges') }}
      </Win11Button>
      <Win11Button :variant="activePresetName ? 'secondary' : 'primary'" :disabled="busy" @click="$emit('save-as')">
        {{ activePresetName ? t('preset.saveAs') : t('preset.saveNew') }}
      </Win11Button>
    </div>

    <button type="button" class="manage-link" :disabled="busy" @click="$emit('manage')">
      <span>{{ t('preset.openManager') }}</span>
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor">
        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 5l7 7-7 7" />
      </svg>
    </button>
  </section>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import '../../i18n/presetLocaleExtensions'
import { t, currentLanguage } from '../../i18n'
import { formatTrackName } from '../../types/defaults'
import type { Preset } from '../../utils/presetManager'
import { Win11Button, Win11Select } from '../win11'

const props = defineProps<{
  presets: Preset[]
  activePresetName: string | null
  isDirty: boolean
  busy: boolean
}>()

const emit = defineEmits<{
  select: [name: string]
  'save-active': []
  'save-as': []
  manage: []
}>()

const displayName = computed(() => props.activePresetName || t('preset.temporaryConfig'))
const activePreset = computed(() => props.presets.find(preset => preset.name === props.activePresetName))
function presetMeta(preset?: Preset) {
  const track = preset?.track ? formatTrackName(preset.track, currentLanguage.value) : ''
  return [track, preset?.carGroup].filter(Boolean).join(' · ')
}

const options = computed(() => props.presets.map(preset => ({
  value: preset.name,
  searchText: [preset.name, preset.track, presetMeta(preset), preset.description].filter(Boolean).join(' '),
  label: [preset.name, presetMeta(preset)].filter(Boolean).join(' · ')
})))

function handleSelect(value: string | number) {
  const name = String(value)
  if (name && name !== props.activePresetName) emit('select', name)
}
</script>

<style scoped>
.preset-workspace {
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  gap: 10px;
  color: var(--win11-text);
}
header, .manage-link, .status {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
}
header, .preset-info > span {
  color: var(--win11-text-secondary);
  font-size: var(--type-caption);
}
header { font-weight: var(--weight-emphasis); }
.status::before {
  content: '';
  width: 7px;
  height: 7px;
  border-radius: 50%;
  background: rgb(var(--win11-connected-rgb));
}
.status.dirty::before { background: rgb(var(--win11-warning-text-rgb)); }
.preset-info {
  display: grid;
  gap: 3px;
  text-align: left;
  min-width: 0;
  overflow-wrap: anywhere;
}
.preset-info strong {
  font-size: var(--type-body);
  font-weight: var(--weight-emphasis);
  line-height: 1.45;
  max-height: 16vh;
  overflow-y: auto;
}
.quick-switch :deep(.win11-select-trigger) {
  height: auto;
  gap: 8px;
  padding: 10px 12px;
}
.quick-switch :deep(.win11-select-trigger svg) { flex-shrink: 0; }
.quick-switch :deep(.win11-select-dropdown) {
  bottom: calc(100% + 6px);
  margin: 0;
  width: min(320px, calc(100vw - 32px));
}
.quick-switch :deep(.win11-select-options) { max-height: min(260px, 35vh); }
.quick-switch :deep(.win11-select-option) { overflow-wrap: anywhere; }
.workspace-actions { display: flex; gap: 8px; }
.workspace-actions :deep(.win11-button) {
  flex: 1 0 auto;
  padding-inline: 8px;
  min-height: 34px;
  height: auto;
  font-size: 13px;
}
.manage-link {
  min-height: 28px;
  font-size: 13px;
  color: var(--win11-text-secondary);
}
.manage-link svg { width: 15px; height: 15px; }
.manage-link:hover { color: var(--win11-text); }
.manage-link:disabled { opacity: .5; }
@media (max-height: 740px) {
  .preset-workspace { gap: 6px; }
  .quick-switch :deep(.win11-select-trigger) { padding-block: 6px; }
}
</style>
