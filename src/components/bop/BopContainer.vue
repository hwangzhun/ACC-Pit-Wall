<template>
  <div class="bop-container">
    <ConfigSection icon="controls" :title="t('workspace.adjustments')">
      <template #aside>
        <div class="config-actions">
          <Win11Button v-if="selectedRows.length" variant="danger" @click="handleBatchDelete">
            {{ t('common.batchDelete') }} ({{ selectedRows.length }})
          </Win11Button>
          <Win11Button variant="secondary" @click="showImportDialog = true">{{ t('bop.importFromLfm') }}</Win11Button>
          <Win11Button @click="handleAddEntry">+ {{ t('bop.addEntry') }}</Win11Button>
        </div>
      </template>
      <div v-if="entries.length" class="filter-bar">
        <Win11Input v-model="searchKeyword" :placeholder="t('bop.searchHint')" clearable prefix-icon="search" />
        <Win11Select v-model="selectedTrack" :options="trackOptions" />
        <Win11Select v-model="selectedClass" :options="classOptions" />
        <label class="changed-only">
          <input v-model="changedOnly" type="checkbox" />
          {{ t('bop.changedOnly') }}
        </label>
      </div>

      <div v-if="filteredEntries.length">
        <div class="bop-summary" :aria-label="t('bop.summary')">
          <span>{{ t('bop.visibleEntries') }} <strong>{{ summary.total }}</strong></span>
          <span>{{ t('bop.addedBallast') }} <strong>{{ summary.positive }}</strong></span>
          <span>{{ t('bop.reducedBallast') }} <strong>{{ summary.negative }}</strong></span>
          <span>{{ t('bop.restrictorActive') }} <strong>{{ summary.restricted }}</strong></span>
          <span :class="{ warning: summary.duplicates }">{{ t('bop.duplicateEntries') }} <strong>{{ summary.duplicates }}</strong></span>
        </div>
        <BopDataTable
          ref="tableRef"
          :entries="filteredEntries"
          @edit="handleEdit"
          @delete="handleDelete"
          @selection-change="handleSelectionChange"
        />
      </div>
      <div v-else-if="entries.length" class="config-empty">
        <strong>{{ t('workspace.noMatches') }}</strong>
        <Win11Button variant="secondary" @click="resetFilters">{{ t('workspace.resetFilters') }}</Win11Button>
      </div>
      <div v-else class="config-empty">
        <TechIcons name="BalanceIcon" class="balance-icon" />
        <strong>{{ t('workspace.emptyBop') }}</strong>
        <span>{{ t('workspace.emptyBopHint') }}</span>
      </div>
    </ConfigSection>

    <BopImportDialog
      v-model="showImportDialog"
      :existing="entries"
      :current-track="currentTrack"
      @import-entries="handleImportEntries"
    />
    <Win11Dialog v-model="editingDialogVisible" :title="t(addingEntry ? 'title.addBop' : 'title.editBop')" width="760px" @close="handleCancelEdit">
      <div class="edit-dialog-body">
        <BopEditPanel v-if="editingEntry" :teams="teams" :entry="editingEntry" @save="handleSave" @cancel="handleCancelEdit" />
      </div>
    </Win11Dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, watch } from 'vue'
import type { Bop, BopEntry, Entry } from '../../types/configuration'
import BopDataTable from './BopDataTable.vue'
import BopEditPanel from './BopEditPanel.vue'
import BopImportDialog from './BopImportDialog.vue'
import { t, tr } from '../../i18n'
import { notify } from '../win11'
import { getCarLocalizedName, useTrackName } from '../../i18n/mappings'
import { getCarClass } from './utils'
import ConfigSection from '../ConfigSection.vue'
import TechIcons from '../TechIcons.vue'
import { Win11Input, Win11Button, Win11Dialog, Win11Select } from '../win11'

const props = defineProps<{
  teams: Entry[]
  bop: Bop
  currentTrack?: string
}>()
const emit = defineEmits<{ (e: 'update:bop', value: Bop): void }>()
const bopRef = ref<Bop>(props.bop)
watch(() => props.bop, value => { bopRef.value = value }, { deep: true })
watch(bopRef, value => emit('update:bop', value), { deep: true })
const entries = computed({ get: () => bopRef.value.entries, set: value => { bopRef.value.entries = value } })

const searchKeyword = ref('')
const selectedTrack = ref('all')
const selectedClass = ref('all')
const changedOnly = ref(false)
const selectedRows = ref<BopEntry[]>([])
const addingEntry = ref(false)
const editingEntry = ref<BopEntry | null>(null)
const showImportDialog = ref(false)
const tableRef = ref<InstanceType<typeof BopDataTable> | null>(null)
const editingDialogVisible = computed({ get: () => editingEntry.value !== null, set: visible => { if (!visible) editingEntry.value = null } })

const trackOptions = computed(() => [
  { label: t('bop.allTracks'), value: 'all' },
  ...Array.from(new Set([
    ...entries.value.map(entry => entry.track),
    ...(props.currentTrack?.trim() ? [props.currentTrack.trim()] : [])
  ])).sort().map(track => ({ label: useTrackName(track).value, value: track }))
])
const classOptions = computed(() => [
  { label: t('bop.allClasses'), value: 'all' },
  { label: 'GT3', value: 'GT3' }, { label: 'GT4', value: 'GT4' }, { label: 'GT2', value: 'GT2' }, { label:'GTC',value:'GTC' }, {label:'TCX',value:'TCX'}
])

const filteredEntries = computed(() => {
  const keyword = searchKeyword.value.trim().toLowerCase()
  return entries.value.filter(entry => {
    if (selectedTrack.value !== 'all' && entry.track !== selectedTrack.value) return false
    if (selectedClass.value !== 'all' && getCarClass(entry.carModel) !== selectedClass.value) return false
    if (changedOnly.value && entry.ballastKg === 0 && entry.restrictor === 0) return false
    if (!keyword) return true
    return entry.track.toLowerCase().includes(keyword) ||
      useTrackName(entry.track).value.toLowerCase().includes(keyword) ||
      getCarLocalizedName(entry.carModel).toLowerCase().includes(keyword) ||
      String(entry.carModel).includes(keyword)
  })
})

const summary = computed(() => {
  const visible = filteredEntries.value
  const keys = new Set<string>()
  let duplicates = 0
  for (const entry of visible) {
    const key = entryKey(entry)
    if (keys.has(key)) duplicates++
    keys.add(key)
  }
  return {
    total: visible.length,
    positive: visible.filter(entry => entry.ballastKg > 0).length,
    negative: visible.filter(entry => entry.ballastKg < 0).length,
    restricted: visible.filter(entry => entry.restrictor > 0).length,
    duplicates
  }
})

watch([selectedTrack, selectedClass, changedOnly, searchKeyword, entries], clearSelection)
watch(() => entries.value.length, count => {
  if (!count) resetFilters()
})

function resetFilters() {
  selectedTrack.value = 'all'
  selectedClass.value = 'all'
  changedOnly.value = false
  searchKeyword.value = ''
}

function entryKey(entry: BopEntry) { return `${entry.track}:${entry.carModel}` }
function clearSelection() { selectedRows.value = []; tableRef.value?.clearSelection() }
function handleSelectionChange(rows: BopEntry[]) { selectedRows.value = rows }
function handleEdit(entry: BopEntry) {
  addingEntry.value = false
  editingEntry.value = entry
}
function handleDelete(entry: BopEntry) { entries.value = entries.value.filter(item => item !== entry); clearSelection() }
function handleBatchDelete() { const rows=new Set(selectedRows.value); entries.value=entries.value.filter(item=>!rows.has(item)); clearSelection() }
function handleAddEntry() {
  addingEntry.value = true
  const track = selectedTrack.value === 'all'
    ? props.currentTrack?.trim() || 'monza'
    : selectedTrack.value
  editingEntry.value = { track, carModel: 0, ballastKg: 0, restrictor: 0 }
}
async function handleSave(entry: BopEntry) {
  const original=editingEntry.value
  const collision=entries.value.find(x=>x!==original && entryKey(x)===entryKey(entry))
  if(collision && !await notify.confirm({title:tr('已有相同条目','Matching entry exists'),message:tr('覆盖该赛道和车型的已有设置？','Replace the settings for this track and model?')}))return
  const next=entries.value.filter(x=>x!==collision)
  const index=original && !addingEntry.value?next.indexOf(original):-1
  if(index<0)next.push(entry)
  else next[index]=entry
  entries.value=next
  editingEntry.value=null
}
function handleCancelEdit() { editingEntry.value = null }
async function handleImportEntries(imported:BopEntry[]){
  const incoming=new Map(imported.map(e=>[entryKey(e),e]))
  if(incoming.size!==imported.length || summary.value.duplicates || new Set(entries.value.map(entryKey)).size!==entries.value.length) {
    notify.error(tr('检测到重复键，请先核对赛道与车型。','Resolve duplicate track and car combinations before importing.'))
    return
  }
  const matches=entries.value.filter(e=>incoming.has(entryKey(e))).length
  if(matches && !await notify.confirm({title:tr('合并 BoP','Merge BoP'),message:tr('将覆盖已有条目 ','Matching entries to replace ')+matches+' · '+tr('新增 ','New ')+(imported.length-matches)}))return
  entries.value=[...entries.value.filter(e=>!incoming.has(entryKey(e))),...imported]
  clearSelection()
}
</script>

<style scoped>
.filter-bar {
  display: grid;
  grid-template-columns: minmax(0, 1.5fr) minmax(0, 1fr) minmax(0, .75fr) auto;
  align-items: center;
  gap: 10px;
}
.changed-only {
  display: flex;
  gap: 8px;
  align-items: center;
  cursor: pointer;
  accent-color: var(--win11-accent);
}
.bop-summary {
  display: flex;
  gap: 8px 24px;
  flex-wrap: wrap;
  margin: 16px 0;
  color: var(--win11-text-secondary);
  font-size: var(--type-caption);
}
.bop-summary strong {
  color: var(--win11-text);
  margin-left: 4px;
  font-size: var(--type-body);
}
.bop-summary .warning, .bop-summary .warning strong {
  color: rgb(var(--win11-warning-text-rgb));
}
.balance-icon { width: 48px; height: 48px; }
.edit-dialog-body { height: min(72vh, 565px); }
@container (max-width: 760px) {
  .filter-bar { grid-template-columns: repeat(2, minmax(0, 1fr)); }
}
@container (max-width: 450px) {
  .filter-bar { grid-template-columns: minmax(0, 1fr); }
}
</style>
