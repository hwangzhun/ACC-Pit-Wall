<template>
  <Win11Dialog
    v-model="visible"
    :title="t('preset.title')"
    width="min(980px, calc(100vw - 32px))"
  >
    <div class="manager-toolbar">
      <div>
        <strong>{{ t('preset.saved') }} · {{ presets.length }}</strong>
        <span>{{ t('preset.managerHint') }}</span>
      </div>
      <Win11Button variant="primary" :disabled="busy" @click="$emit('save-as')">+ {{ t('preset.saveAsCurrent') }}</Win11Button>
    </div>

    <div class="preset-manager">
      <section class="preset-list">
        <Win11Input
          v-model="searchQuery"
          :placeholder="t('preset.searchPlaceholder')"
          prefix-icon="search"
          clearable
          size="small"
        />
        <div class="preset-list-content">
          <button
            v-for="preset in filteredPresets"
            :key="preset.name"
            type="button"
            class="preset-item"
            :class="{ selected: selectedPresetName === preset.name, active: activePresetName === preset.name }"
            :aria-pressed="selectedPresetName === preset.name"
            :disabled="busy"
            @click="$emit('select', preset.name)"
          >
            <div class="preset-name-row">
              <strong :title="preset.name">{{ preset.name }}</strong>
              <Win11Tag v-if="activePresetName === preset.name" size="small" type="success">{{ t('preset.inUse') }}</Win11Tag>
            </div>
            <div class="preset-tags">
              <span>{{ trackLabel(preset.track) }}</span>
              <span>{{ preset.carGroup || t('preset.unset') }}</span>
            </div>
            <small>{{ formatDate(preset.updatedAt) }}</small>
          </button>
        </div>
      </section>

      <section class="preset-detail">
        <div v-if="!filteredPresets.length" class="detail-state">
          <strong>{{ searchQuery ? t('preset.noSearchResults') : t('preset.noPresets') }}</strong>
          <span>{{ searchQuery ? t('preset.tryAnotherSearch') : t('preset.saveFirstHint') }}</span>
        </div>
        <div v-else-if="detailLoading" class="detail-state">{{ t('common.loading') }}</div>
        <template v-else-if="selectedPresetDetails">
          <div class="detail-scroll">
            <div class="detail-heading">
              <h3>{{ selectedPresetDetails.name }}</h3>
              <Win11Tag v-if="selectedIsActive" size="small" :type="isDirty ? 'warning' : 'success'">
                {{ isDirty ? t('preset.savedPreview') : t('preset.inUse') }}
              </Win11Tag>
            </div>
            <p v-if="selectedPresetDetails.description">{{ selectedPresetDetails.description }}</p>
            <div class="race-line">
              <strong>{{ trackLabel(summary.track) }}</strong>
              <b>{{ summary.carGroup || t('preset.unset') }}</b>
              <span>{{ t('preset.maxCarSlots') }} {{ summary.maxCarSlots }}</span>
            </div>
            <div class="schedule-title">
              <h4>{{ t('preset.sessions') }}</h4>
              <span v-if="sessions.length">{{ t('eventPage.summaryDuration').replace('{minutes}', String(totalMinutes)) }}</span>
            </div>
            <ol v-if="sessions.length">
              <li v-for="(session, index) in sessions" :key="index">
                <strong>{{ sessionNames[session.sessionType] || session.sessionType }}</strong>
                <span>{{ days[session.dayOfWeekend - 1] }} {{ String(session.hourOfDay).padStart(2, '0') }}:00</span>
                <span>×{{ session.timeMultiplier }}</span>
                <b>{{ session.sessionDurationMinutes }} min</b>
              </li>
            </ol>
            <p v-else>{{ t('eventPage.sessionsSubtitle') }}</p>

            <h4>{{ t('preset.weather') }}</h4>
            <dl class="weather">
              <div><dt>{{ t('preset.ambientTemp') }}</dt><dd>{{ summary.ambientTemp }} °C</dd></div>
              <div><dt>{{ t('preset.cloudLevel') }}</dt><dd>{{ Math.round(summary.cloudLevel * 100) }}%</dd></div>
              <div><dt>{{ t('preset.rain') }}</dt><dd>{{ Math.round(summary.rain * 100) }}%</dd></div>
              <div><dt>{{ t('preset.weatherRandomness') }}</dt><dd>{{ summary.weatherRandomness }}</dd></div>
            </dl>

            <h4>{{ t('nav.eventRules') }}</h4>
            <dl class="rules">
              <div><dt>{{ t('preset.mandatoryPitstopCount') }}</dt><dd>{{ summary.mandatoryPitstopCount }}</dd></div>
              <div><dt>{{ t('preset.tyreSetCount') }}</dt><dd>{{ summary.tyreSetCount }}</dd></div>
              <div><dt>{{ t('preset.sectionEntryList') }}</dt><dd>{{ summary.entryCount }} {{ t('common.teams') }}</dd></div>
              <div><dt>{{ t('preset.bopCount') }}</dt><dd>{{ summary.bopCount }}</dd></div>
              <div><dt>{{ t('preset.restrictedAssistCount') }}</dt><dd>{{ summary.restrictedAssistCount }}</dd></div>
              <div><dt>{{ t('assistPage.stabilityTitle') }}</dt><dd>{{ selectedPresetDetails.configs.assistRules.stabilityControlLevelMax }}%</dd></div>
            </dl>
          </div>

          <div class="detail-actions">
            <Win11Button variant="ghost" :disabled="busy" @click="openRename">{{ t('preset.renameAction') }}</Win11Button>
            <Win11Button variant="ghost" class="delete-preset" :disabled="busy" @click="$emit('delete')">{{ t('common.delete') }}</Win11Button>
            <span class="grow"></span>
            <template v-if="selectedIsActive">
              <Win11Button v-if="isDirty" variant="primary" :loading="busy" @click="$emit('update-active')">
                {{ t('preset.saveChanges') }}
              </Win11Button>
              <Win11Button v-if="isDirty" variant="secondary" :disabled="busy" @click="$emit('restore-active')">
                {{ t('preset.restoreSaved') }}
              </Win11Button>
              <Win11Button v-else variant="secondary" disabled>{{ t('preset.currentlyInUse') }}</Win11Button>
            </template>
            <Win11Button v-else variant="primary" :loading="busy" @click="$emit('apply', selectedPresetDetails.name)">
              {{ t('preset.applyPreset') }}
            </Win11Button>
          </div>
        </template>
        <div v-else class="detail-state">
          <strong>{{ t('preset.emptySelect') }}</strong>
          <span>{{ t('preset.previewHint') }}</span>
        </div>
      </section>
    </div>
  </Win11Dialog>

  <Win11Dialog v-model="renameVisible" :title="t('preset.renameDialogTitle')" width="min(500px, calc(100vw - 32px))" :z-index="3100">
    <div class="rename-form">
      <label>{{ t('preset.newName') }}</label>
      <Win11Input v-model="renameName" :placeholder="t('preset.placeholderNewName')" />
      <label>{{ t('preset.description') }}</label>
      <textarea v-model="renameDescription" class="win11-textarea" :rows="3"></textarea>
    </div>
    <template #footer>
      <Win11Button variant="secondary" :disabled="busy" @click="renameVisible = false">{{ t('common.cancel') }}</Win11Button>
      <Win11Button variant="primary" :loading="busy" :disabled="!renameName.trim()" @click="submitRename">{{ t('common.confirm') }}</Win11Button>
    </template>
  </Win11Dialog>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { formatTrackName } from '../types/defaults'
import { getCurrentLanguage, t, currentLanguage } from '../i18n'
import type { Preset, PresetWithData } from '../utils/presetManager'
import { summarizeConfig } from '../utils/configDiff'
import { Win11Button, Win11Dialog, Win11Input, Win11Tag } from './win11'
import '../i18n/presetLocaleExtensions'

const props = defineProps<{
  modelValue: boolean
  presets: Preset[]
  activePresetName: string | null
  selectedPresetName: string | null
  selectedPresetDetails: PresetWithData | null
  isDirty: boolean
  busy: boolean
  detailLoading: boolean
}>()

const emit = defineEmits<{
  'update:modelValue': [value: boolean]
  refresh: []
  select: [name: string]
  apply: [name: string]
  'save-as': []
  'update-active': []
  'restore-active': []
  rename: [payload: { name: string; description: string }]
  delete: []
}>()

const visible = computed({ get: () => props.modelValue, set: value => emit('update:modelValue', value) })
const searchQuery = ref('')
const renameVisible = ref(false)
const renameName = ref('')
const renameDescription = ref('')

const filteredPresets = computed(() => {
  void currentLanguage.value
  const query = searchQuery.value.trim().toLowerCase()
  if (!query) return props.presets
  return props.presets.filter(preset => [
    preset.name,
    preset.description,
    preset.track,
    preset.track ? formatTrackName(preset.track, 'zh') : '',
    preset.track ? formatTrackName(preset.track, 'en') : '',
    preset.carGroup
  ].some(value => (value || '').toLowerCase().includes(query)))
})

const selectedIsActive = computed(() => props.selectedPresetName === props.activePresetName)
const summary = computed(() => summarizeConfig(props.selectedPresetDetails!.configs))
const sessions = computed(() => props.selectedPresetDetails?.configs.event.sessions ?? [])
const totalMinutes = computed(() => sessions.value.reduce((sum, item) => sum + (Number(item.sessionDurationMinutes) || 0), 0))
const sessionNames = computed(() => ({
  P: t('sessionTypes.practice'), Q: t('sessionTypes.qualify'), R: t('sessionTypes.race')
}))
const days = computed(() => [t('daysOfWeekend.friday'), t('daysOfWeekend.saturday'), t('daysOfWeekend.sunday')])

watch(visible, open => {
  searchQuery.value = ''
  if (open) emit('refresh')
})

// Preview only. Applying a preset still requires an explicit action.
watch([visible, filteredPresets, () => props.busy], ([open, items, busy]) => {
  if (!open || busy || !items.length) return
  if (!items.some(item => item.name === props.selectedPresetName)) emit('select', items[0].name)
})

function trackLabel(track?: string) {
  void currentLanguage.value
  return track ? formatTrackName(track, getCurrentLanguage()) : t('preset.unset')
}

function formatDate(value: string) {
  const date = new Date(value)
  return Number.isNaN(date.getTime()) ? value : date.toLocaleDateString(getCurrentLanguage() === 'zh' ? 'zh-CN' : 'en-US')
}

function openRename() {
  renameName.value = props.selectedPresetDetails?.name || ''
  renameDescription.value = props.selectedPresetDetails?.description || ''
  renameVisible.value = true
}

function submitRename() {
  if (!renameName.value.trim()) return
  emit('rename', { name: renameName.value.trim(), description: renameDescription.value.trim() })
  renameVisible.value = false
}
</script>

<style scoped>
.manager-toolbar, .preset-name-row, .detail-heading, .detail-actions, .schedule-title, .race-line {
  display: flex;
  align-items: center;
  gap: 10px;
}
.manager-toolbar, .preset-name-row, .schedule-title { justify-content: space-between; }
.manager-toolbar { margin-bottom: 16px; }
.manager-toolbar span, small, .preset-tags, .detail-state span, p, dt, li span {
  color: var(--win11-text-secondary);
  font-size: var(--type-caption);
}
.manager-toolbar span { display: block; margin-top: 3px; }
.preset-manager {
  --accent: color-mix(in srgb, var(--win11-accent) 65%, var(--win11-text));
  display: grid;
  grid-template-columns: 29% minmax(0, 1fr);
  height: min(606px, calc(90vh - 175px));
  min-height: 300px;
  border: 1px solid var(--win11-border);
  border-radius: 10px;
  overflow: hidden;
}
:global(.light) .preset-manager { --accent: var(--win11-accent); }
.preset-list, .preset-detail {
  display: flex;
  flex-direction: column;
  min-height: 0;
  min-width: 0;
}
.preset-list {
  background: color-mix(in srgb, var(--win11-bg) 58%, var(--win11-surface));
  border-right: 1px solid var(--win11-border);
  padding: 12px;
  gap: 10px;
}
.preset-list-content, .detail-scroll { overflow: auto; flex: 1; }
.preset-item {
  width: 100%;
  padding: 10px 12px;
  text-align: left;
  border-radius: 7px;
  margin-bottom: 4px;
}
.preset-item:hover { background: var(--win11-control-bg); }
.preset-item.selected {
  background: color-mix(in srgb, var(--win11-accent) 13%, var(--win11-surface));
  box-shadow: inset 3px 0 var(--win11-accent);
}
.preset-name-row strong { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.preset-tags { display: flex; flex-wrap: wrap; gap: 4px 12px; margin: 4px 0 1px; overflow-wrap: anywhere; }
.detail-scroll { padding: 18px 22px; overflow-wrap: anywhere; font-variant-numeric: tabular-nums; }
.detail-state { display: grid; place-content: center; gap: 6px; text-align: center; flex: 1; }
h3 { font-size: var(--type-heading); font-weight: 600; }
h4 { font-weight: 600; }
p { margin-top: 5px; white-space: pre-line; }
.detail-heading, .race-line, .detail-actions { flex-wrap: wrap; }
.race-line {
  margin: 14px 0 18px;
  padding: 12px 14px;
  background: color-mix(in srgb, var(--win11-accent) 10%, var(--win11-surface));
  border-radius: 7px;
}
.race-line strong { font-size: var(--type-section); }
.race-line b, .schedule-title span { color: var(--accent); }
.race-line span { margin-left: auto; }
.schedule-title span { font-size: var(--type-caption); }
ol { margin-top: 6px; }
li {
  display: grid;
  grid-template-columns: 1.1fr 1.2fr .5fr .8fr;
  align-items: center;
  padding: 7px 0;
  border-bottom: 1px solid var(--win11-border);
}
li b { text-align: right; }
.detail-scroll > h4 { margin: 17px 0 8px; }
dl { display: grid; gap: 8px 18px; }
.weather { grid-template-columns: repeat(4, 1fr); }
.rules { grid-template-columns: repeat(2, minmax(0,1fr)); gap: 0 24px; }
.rules div { display: flex; gap: 8px; justify-content: space-between; align-items: center; border-top: 1px solid var(--win11-border); padding: 7px 0; }
dd { font-weight: 600; }
.detail-actions { padding: 12px; border-top: 1px solid var(--win11-border); gap: 6px; }
.detail-actions .delete-preset { color: rgb(var(--win11-error-text-rgb)); }
.rename-form { display: grid; gap: 8px; }
.win11-textarea { padding: 10px; background: var(--win11-control-bg); border-radius: 6px; resize: vertical; }
@media(max-width: 820px) {
  .weather { grid-template-columns: repeat(2, 1fr); }
  .rules { grid-template-columns: 1fr; }
  .detail-scroll { padding: 14px; }
  .manager-toolbar { flex-wrap: wrap; }
}
@media(max-width: 680px) {
  .preset-manager { grid-template-columns: 1fr; grid-template-rows: 148px auto; height: auto; max-height: none; }
  .preset-list { border-right: 0; border-bottom: 1px solid var(--win11-border); }
  .detail-scroll { flex: auto; }
  .preset-detail { min-height: 140px; }
  li { grid-template-columns: 1fr 1fr; }
}
</style>
