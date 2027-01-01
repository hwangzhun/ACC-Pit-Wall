<template>
  <div class="entry-list-form">
    <ConfigSection icon="team" :title="t('workspace.teams')">
      <template #aside>
        <div class="config-actions">
          <Win11Button variant="secondary" @click="showImportMenu = true">{{ t('common.importExport') }}</Win11Button>
          <Win11Button @click="editingEntry = null; dialogVisible = true">+ {{ t('common.addTeam') }}</Win11Button>
        </div>
      </template>
      <ConfigToggle
        v-model="forceEntryListModel"
        :label="t('form.forceEntryList')"
        :description="t('description.forceEntryList')"
      />
      <div v-if="entryList.entries.length" class="entry-toolbar">
        <Win11Input v-model="searchKeyword" :placeholder="t('placeholder.searchEntry')" prefix-icon="search" clearable />
        <div class="sort-controls">
          <Win11Select v-model="sortBy" :options="sortOptions" :placeholder="t('common.sortBy')" />
          <Win11Button variant="secondary" :title="t('workspace.' + sortOrder)" @click="toggleSortOrder">
            <svg width="18" height="18" viewBox="0 0 24 24" stroke="currentColor" fill="none" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
              <path d="M3 6h8M3 12h6M3 18h4" />
              <path :d="sortOrder === 'asc' ? 'M17 19V5m-4 4 4-4 4 4' : 'M17 5v14m-4-4 4 4 4-4'" />
            </svg>
          </Win11Button>
        </div>
        <div class="win11-view-toggle">
          <button
            class="view-toggle-btn"
            :class="{ active: viewMode === 'card' }"
            @click="viewMode = 'card'"
            :title="t('common.viewCard')"
          >
            <svg class="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 6a2 2 0 012-2h2a2 2 0 012 2v2a2 2 0 01-2 2H6a2 2 0 01-2-2V6zM14 6a2 2 0 012-2h2a2 2 0 012 2v2a2 2 0 01-2 2h-2a2 2 0 01-2-2V6zM4 16a2 2 0 012-2h2a2 2 0 012 2v2a2 2 0 01-2 2H6a2 2 0 01-2-2v-2zM14 16a2 2 0 012-2h2a2 2 0 012 2v2a2 2 0 01-2 2h-2a2 2 0 01-2-2v-2z" />
            </svg>
          </button>
          <button
            class="view-toggle-btn"
            :class="{ active: viewMode === 'table' }"
            @click="viewMode = 'table'"
            :title="t('common.viewTable')"
          >
            <svg class="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M3 4h18v16H3zM3 10h18M3 15h18M9 4v16" />
            </svg>
          </button>
        </div>
      </div>

      <div v-if="entryList.entries.length" class="config-actions list-summary">
        <span>{{ filteredEntries.length }} {{ filteredEntries.length===1?tr('车队','Team'):t('common.teams') }} · {{ totalDrivers }} {{ totalDrivers===1?tr('车手','Driver'):t('common.drivers') }}</span>
        <Win11Button
          v-if="hasHealthIssues || showHealthIssuesOnly"
          :aria-pressed="showHealthIssuesOnly"
          variant="warning"
          size="small"
          @click="showHealthIssuesOnly = !showHealthIssuesOnly"
          :class="{ 'is-active': showHealthIssuesOnly }"
        >
          <svg class="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-3L13.732 4c-.77-1.333-2.694-1.333-3.464 0L3.34 16c-.77 1.333.192 3 1.732 3z" />
          </svg>
          {{ t('common.healthIssues') }} ({{ healthIssueCount }})
        </Win11Button>
        <template v-if="selectedEntries.length">
          <Win11Button variant="danger" size="small" @click="handleBatchDelete">
            {{ t('common.deleteCount').replace('{count}', selectedEntries.length.toString()) }}
          </Win11Button>
          <Win11Button variant="secondary" size="small" @click="selectedEntries = []">{{ t('common.cancel') }}</Win11Button>
        </template>
      </div>

      <!-- 卡片视图 -->
      <div v-if="filteredEntries.length > 0 && viewMode === 'card'" class="entries-grid">
        <div
          v-for="(entry, index) in filteredEntries"
          :key="index"
          class="win11-entry-card"
          :class="{ 'is-selected': isSelected(entry) }"
        >
          <div class="entry-card-header">
            <input
              type="checkbox"
              :checked="isSelected(entry)"
              @change="(e) => toggleSelection(entry, (e.target as HTMLInputElement).checked)"
              class="win11-checkbox"
            />
            <span class="race-number">#{{ entry.raceNumber }}</span>
            <div class="team-info">
              <input
                v-if="editingTeamName === entry"
                v-model="entry.teamName"
                class="win11-input team-name-input"
                @blur="editingTeamName = null"
                @keyup.enter="editingTeamName = null"
              />
              <span
                v-else
                class="team-name"
                @click="startEditingTeamName(entry)"
              >
                {{ entry.teamName || t('common.unnamedTeam') }}
              </span>
              <span v-if="entry.forcedCarModel > -1" class="car-model-badge">
                {{ getCarLocalizedName(entry.forcedCarModel) }}
              </span>
            </div>
            <div class="entry-actions">
              <button class="win11-icon-btn" :title="t('common.edit')" @click="handleCommand('edit', entry, index)">
                <svg class="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                  <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M11 5H6a2 2 0 00-2 2v11a2 2 0 002 2h11a2 2 0 002-2v-5m-1.414-9.414a2 2 0 112.828 2.828L11.828 15H9v-2.828l8.586-8.586z" />
                </svg>
              </button>
              <button class="win11-icon-btn danger" :title="t('common.delete')" @click="handleCommand('delete', entry, index)">
                <svg class="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                  <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16" />
                </svg>
              </button>
            </div>
          </div>

          <div class="drivers-list">
            <p v-if="totals(entry)" class="config-caption">{{tr('当前赛道合计','Track total')}} · {{totals(entry)}}</p>
            <button
              class="win11-driver-expand-btn"
              @click.stop="toggleDriversExpanded(entry)"
            >
              <span class="driver-count-badge">{{ entry.drivers.length }}</span>
              <span class="driver-count-label">{{ entry.drivers.length===1?tr('车手','Driver'):t('common.drivers') }}</span>
              <svg
                class="expand-icon"
                :class="{ expanded: isDriversExpanded(entry) }"
                fill="none" viewBox="0 0 24 24" stroke="currentColor"
              >
                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 9l-7 7-7-7" />
              </svg>
              <span v-if="entryHealthIssues(entry).length > 0" class="health-badge" :title="t('common.healthIssues')">
                <svg class="w-3 h-3" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                  <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-3L13.732 4c-.77-1.333-2.694-1.333-3.464 0L3.34 16c-.77 1.333.192 3 1.732 3z" />
                </svg>
              </span>
            </button>

            <div v-if="isDriversExpanded(entry)" class="drivers-list-detail">
              <div
                v-for="(driver, driverIndex) in entry.drivers"
                :key="driverIndex"
                class="win11-driver-item"
                :class="{ 'has-issue': !isDriverHealthy(entry, driverIndex) }"
                @click="openDriverDialog(entry, driverIndex)"
              >
                <span :class="['category-pill', `cat-${driver.driverCategory}`]">
                  {{ getCategoryName(driver.driverCategory) }}
                </span>
                <span class="driver-name">{{[driver.firstName,driver.lastName].filter(Boolean).join(" ") || tr("游戏内姓名","In-game name")}}</span>
                <span class="driver-id">{{ driver.playerID }}</span>
                <button
                  class="win11-icon-btn danger"
                  v-if="entry.drivers.length>1" @click.stop="removeDriverFromEntry(entry, driverIndex)"
                >
                  <svg class="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" />
                  </svg>
                </button>
              </div>
              <button

                class="win11-add-driver-btn"
                @click="openDriverDialog(entry)"
              >
                <svg class="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                  <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 4v16m8-8H4" />
                </svg>
                {{ t('common.addDriver') }}
              </button>
            </div>
          </div>
        </div>
      </div>

      <!-- 表格视图 -->
      <EntryListTableView
        v-if="filteredEntries.length > 0 && viewMode === 'table'"
        :entries="filteredEntries"
        v-model:selected="selectedEntries"
        @edit="(entry) => handleCommand('edit', entry, 0)"
        @delete="(entry) => handleCommand('delete', entry, 0)"
      />


      <div v-if="!filteredEntries.length" class="config-empty">
        <template v-if="entryList.entries.length">
          <strong>{{ t('workspace.noMatches') }}</strong>
          <Win11Button variant="secondary" @click="searchKeyword = ''; showHealthIssuesOnly = false">
            {{ t('workspace.resetFilters') }}
          </Win11Button>
        </template>
        <template v-else>
          <svg class="w-12 h-12" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="1.2">
            <path d="M6 8a4 4 0 1 0 8 0 4 4 0 1 0-8 0M3 20a7 6 0 0 1 14 0m0-15a3 3 0 0 1 0 6m1 4q4 1 4 5" />
          </svg>
          <strong>{{ t('common.noEntryList') }}</strong>
          <Win11Button variant="secondary" @click="showImportMenu = true">{{ t('common.importCsv') }}</Win11Button>
        </template>
      </div>
    </ConfigSection>

    <Win11Dialog
      v-model="showImportMenu"
      :title="t('common.importExport')"
      width="560px"
    >
      <div class="entry-io-section">
        <p class="entry-io-section-title">{{ t('common.importFromFile') }}</p>
        <div class="entry-io-row">
          <label class="entry-picker">
            <span>{{t('common.importCsv')}}</span>
            <small>{{tr('CSV 或制表符分隔文本','CSV or tab-separated text')}}</small>
            <input type="file" accept=".csv,.txt" @change="handleCsvFileChange" />
          </label>
          <label class="entry-picker">
            <span>{{t('common.importJson')}}</span>
            <small>entrylist.json</small>
            <input type="file" accept=".json" @change="handleJsonFileChange" />
          </label>
        </div>
        <p class="config-caption">{{t('common.importCsvFormat')}}</p>
        <button class="underline text-sm" @click="downloadCsv(true)">{{tr('下载标准 CSV 模板','Download CSV template')}}</button>
      </div>

      <section v-if="draft || problems.length" class="import-summary">
        <strong>{{filename}}</strong>
        <div v-if="draft" class="flex gap-5">
          <label><input type="radio" v-model="mergeWithExisting" :value="true"> {{tr('追加车队','Append teams')}}</label>
          <label><input type="radio" v-model="mergeWithExisting" :value="false"> {{tr('替换原名单','Replace list')}}</label>
        </div>
        <div v-if="draft" class="import-counts">
          <span>{{tr('导入车队','Teams')}}<b>{{draft.entries.length}}</b></span>
          <span>{{tr('导入车手','Drivers')}}<b>{{draft.entries.reduce((n,e)=>n+e.drivers.length,0)}}</b></span>
          <span>{{tr('确认后车队','Final teams')}}<b>{{candidate.entries.length}}</b></span>
        </div>
        <div style="max-height:150px;overflow:auto" v-if="problems.length||notes.length||reviewIssues.length">
          <p class="win11-error" v-for="(error,i) in problems" :key="i">{{error}}</p>
          <p v-for="note in notes" :key="note">{{note}}</p>
          <p v-for="(issue,i) in reviewIssues" :key="i" :class="{'win11-error':!issue.warning}">{{issue.message}}</p>
        </div>
      </section>
      <Win11Divider />

      <div class="entry-io-section">
        <p class="entry-io-section-title">{{ t('common.exportToFile') }}</p>
        <div class="entry-io-export-row">
          <div class="entry-io-export-item">
            <Win11Button variant="secondary" :disabled="exportBlocked" @click="handleExportJson" block>
              {{ t('common.exportJson') }}
            </Win11Button>
            <span class="entry-io-export-hint">JSON</span>
          </div>
          <div class="entry-io-export-item">
            <Win11Button variant="secondary" :disabled="exportBlocked" @click="downloadCsv(false)" block>
              {{ t('common.exportCsv') }}
            </Win11Button>
            <span class="entry-io-export-hint">CSV</span>
          </div>
        </div>
      </div>

      <template #footer>
        <Win11Button v-if="draft" :disabled="blocked" @click="applyImport">{{tr('确认导入','Confirm import')}}</Win11Button>
        <Win11Button variant="secondary" @click="showImportMenu = false">
          {{ t('common.close') }}
        </Win11Button>
      </template>
    </Win11Dialog>

    <EntryDialog
      ref="entryDialog"
      @close="editingEntry = null"
      v-model:visible="dialogVisible"
      :edit-entry="editingEntry"
      @confirm="handleDialogConfirm"
    />
  </div>
</template>

<script setup lang="ts">
import ConfigSection from './ConfigSection.vue'
import ConfigToggle from './ConfigToggle.vue'
import { ref, computed, nextTick, watch } from 'vue'
import type { EntryList, Entry } from '../types/configuration'
import { t,tr,currentLanguage } from '../i18n'
import { isValidSteamId } from '../utils/steamId'
import { Win11Input, Win11Select, Win11Button, Win11Dialog, Win11Divider, notify } from './win11'
import { parseCSV,encodeCSV,csvTemplate } from '../utils/csvParser'
import { entryIssues,normalizeList,validNumber,combinedBop } from '../utils/configCheck'
import { downloadSingleConfig } from '../utils/configManager'
import type { AllConfigs } from '../types/configuration'
import { getCarLocalizedName,driverCategoryTranslations } from '../i18n/mappings'
import EntryDialog from './EntryDialog.vue'
import EntryListTableView from './entrylist/EntryListTableView.vue'

const props = defineProps<{
  configs:AllConfigs
  entryList: EntryList
}>()

const emit = defineEmits<{
  'update:entryList': [value: EntryList]
}>()

const searchKeyword = ref('')
const sortBy = ref('teamName')
const sortOrder = ref<'asc' | 'desc'>('asc')
const showImportMenu = ref(false)

const mergeWithExisting = ref(true)
const filename=ref('')
const draft = ref<EntryList>()
const problems=ref<string[]>([])
const notes=ref<string[]>([])
const candidate = computed<EntryList>(()=>mergeWithExisting.value ? {
  ...props.entryList,entries:[...props.entryList.entries,...(draft.value?.entries??[])]
} : draft.value??props.entryList)
const reviewIssues=computed(()=>draft.value ? entryIssues(candidate.value,props.configs):[])
const blocked=computed(()=>!draft.value?.entries.length || problems.value.length>0 || reviewIssues.value.some(i=>!i.warning))
const exportBlocked=computed(()=>entryIssues(props.entryList,props.configs).some(i=>!i.warning) || !!(props.entryList.forceEntryList && props.configs.configuration.registerToLobby && !props.configs.settings.password))
function totals(e:Entry){
  const b=props.configs.bop.entries.find(x=>x.track===props.configs.event.track && x.carModel===e.forcedCarModel)
  return b?combinedBop(e,b):''
}
const dialogVisible = ref(false)
const editingEntry = ref<Entry | null>(null)
const entryDialog = ref<InstanceType<typeof EntryDialog> | null>(null)
const editingTeamName = ref<Entry | null>(null)
const selectedEntries = ref<Entry[]>([])
const viewMode = ref<'card' | 'table'>('card')
const showHealthIssuesOnly = ref(false)
const expandedEntries = ref<Set<Entry>>(new Set())

const sortOptions = computed(() => [
  { value: 'teamName', label: t('common.teamNameLabel') },
  { value: 'raceNumber', label: t('common.raceNumberLabel') },
  { value: 'driverCount', label: t('common.driverCountLabel') }
])

const forceEntryListModel = computed({
  get: () => props.entryList.forceEntryList,
  set: (val) => {
    props.entryList.forceEntryList = val
    emit('update:entryList', props.entryList)
  }
})

const filteredEntries = computed(() => {
  let entries = [...props.entryList.entries]

  if (searchKeyword.value) {
    const keyword = searchKeyword.value.toLowerCase()
    entries = entries.filter(e =>
      e.teamName.toLowerCase().includes(keyword) ||
      e.raceNumber.toString().includes(keyword) ||
      e.drivers.some(d =>
        d.firstName.toLowerCase().includes(keyword) ||
        d.lastName.toLowerCase().includes(keyword) ||
        d.playerID.toLowerCase().includes(keyword)
      )
    )
  }

  if (showHealthIssuesOnly.value) {
    entries = entries.filter(e => entryHealthIssues(e).length > 0)
  }

  entries.sort((a, b) => {
    let comparison = 0
    if (sortBy.value === 'teamName') {
      comparison = a.teamName.localeCompare(b.teamName)
    } else if (sortBy.value === 'raceNumber') {
      comparison = a.raceNumber - b.raceNumber
    } else if (sortBy.value === 'driverCount') {
      comparison = a.drivers.length - b.drivers.length
    }
    return sortOrder.value === 'asc' ? comparison : -comparison
  })

  return entries
})

const totalDrivers = computed(() => {
  return filteredEntries.value.reduce((sum, entry) => sum + entry.drivers.length, 0)
})

// Keep bulk actions limited to entries that are still visible.
watch(filteredEntries, visible => {
  if (selectedEntries.value.length) {
    const shown = new Set(visible)
    selectedEntries.value = selectedEntries.value.filter(entry => shown.has(entry))
  }
})

function toggleSortOrder() {
  sortOrder.value = sortOrder.value === 'asc' ? 'desc' : 'asc'
}

function isSelected(entry: Entry): boolean {
  return selectedEntries.value.includes(entry)
}

// ---- 健康检查 ----
function entryHealthIssues(entry: Entry): string[] {
  const issues: string[] = []

  if (!validNumber(entry.raceNumber)) issues.push('raceNumber-zero')
  if (entry.drivers.length === 0) issues.push('no-drivers')
  entry.drivers.forEach((d, i) => {
    if (entry.overrideDriverInfo && !d.lastName?.trim()) issues.push(`driver-${i}-empty-name`)
    if (!d.playerID || !isValidSteamId(d.playerID)) issues.push(`driver-${i}-invalid-steamid`)
  })
  return issues
}

const healthIssueCount = computed(() => {
  return filteredEntries.value.reduce((sum, e) => sum + entryHealthIssues(e).length, 0)
})

const hasHealthIssues = computed(() => healthIssueCount.value > 0)

function isDriversExpanded(entry: Entry): boolean {
  return expandedEntries.value.has(entry)
}

function toggleDriversExpanded(entry: Entry) {
  if (expandedEntries.value.has(entry)) {
    expandedEntries.value.delete(entry)
  } else {
    expandedEntries.value.add(entry)
  }
}

function isDriverHealthy(entry: Entry, index: number): boolean {
  return !entryHealthIssues(entry).some(i => i.startsWith(`driver-${index}`))
}

function toggleSelection(entry: Entry, selected: boolean) {
  if (selected) {
    if (!selectedEntries.value.includes(entry)) {
      selectedEntries.value.push(entry)
    }
  } else {
    selectedEntries.value = selectedEntries.value.filter(e => e !== entry)
  }
}

function handleBatchDelete() {
  selectedEntries.value.forEach(entry => {
    const index = props.entryList.entries.indexOf(entry)
    if (index > -1) {
      props.entryList.entries.splice(index, 1)
    }
  })
  selectedEntries.value = []
  emit('update:entryList', props.entryList)
}

function startEditingTeamName(entry: Entry) {
  editingTeamName.value = entry
}

function getCategoryName(category: number): string {
  return driverCategoryTranslations[category]?.[currentLanguage.value] || t('common.categoryUnknown')
}

async function openDriverDialog(entry: Entry, index?: number) {
  editingEntry.value = entry
  dialogVisible.value = true
  // Load the team draft before opening its driver editor.
  await nextTick()
  if (index === undefined) entryDialog.value?.openAddDriver()
  else entryDialog.value?.openEditDriver(index)
}

function removeDriverFromEntry(entry: Entry, driverIndex: number) {
  entry.drivers.splice(driverIndex, 1)
  emit('update:entryList', props.entryList)
}

function handleCommand(command: string, entry: Entry, _index: number) {
  if (command === 'edit') {
    editingEntry.value = entry
    dialogVisible.value = true
  } else if (command === 'delete') {
    const entryIndex = props.entryList.entries.indexOf(entry)
    if (entryIndex > -1) {
      props.entryList.entries.splice(entryIndex, 1)
      emit('update:entryList', props.entryList)
    }
  } else if (command === 'duplicate') {
    const newEntry = JSON.parse(JSON.stringify(entry))
    newEntry.raceNumber=-1
    newEntry.defaultGridPosition=-1
    newEntry.drivers=[]
    newEntry.isServerAdmin=0
    editingEntry.value=null
    props.entryList.entries.push(newEntry)
    emit('update:entryList', props.entryList)
  }
}

function handleDialogConfirm(newEntry: Entry) {
  if (editingEntry.value) {
    const index = props.entryList.entries.indexOf(editingEntry.value)
    if (index > -1) {
      props.entryList.entries[index] = newEntry
    }
  } else {
    props.entryList.entries.push(newEntry)
  }
  emit('update:entryList', props.entryList)
  editingEntry.value = null
}

let requestId = 0
function resetImport(){
  requestId++
  draft.value=undefined
  problems.value=[]
  notes.value=[]
  mergeWithExisting.value=true
}
watch(showImportMenu,resetImport)
async function readImport(event:Event,csv:boolean) {
  const input=event.target as HTMLInputElement
  const file=input.files?.[0]
  if(!file)return
  input.value=''
  resetImport()
  filename.value=file.name
  const request=requestId
  try {
    const bytes=new Uint8Array(await file.arrayBuffer())
    if(request!==requestId)return
    const content=new TextDecoder(bytes[0]===255 && bytes[1]===254 || bytes[1]===0?'utf-16le':'utf-8',{fatal:true}).decode(bytes)
    if(csv){
      const result=parseCSV(content)
      problems.value=result.errors
      if(!result.success) return
      notes.value=result.warnings.filter(note=>!entryIssues(result.entryList).some(x=>x.message===note))
      draft.value=result.entryList
    }else{
      const parsed=JSON.parse(content)
      if(!Array.isArray(parsed?.entries)||!parsed.entries.length)throw Error(tr('名单为空或格式无效','Empty or invalid list'))
      draft.value=normalizeList(parsed)
    }
  } catch(e) {
    if(request===requestId) problems.value=[e instanceof SyntaxError || e instanceof TypeError?t('common.jsonImportFailed'):String((e as Error).message)]
  }
}
function handleCsvFileChange(event:Event){void readImport(event,true)}
function handleJsonFileChange(event:Event){void readImport(event,false)}
function applyImport(){
  if(blocked.value)return
  Object.assign(props.entryList,candidate.value)
  selectedEntries.value=[]
  expandedEntries.value.clear()
  searchKeyword.value=''
  showHealthIssuesOnly.value=false
  showImportMenu.value=false
  emit('update:entryList',props.entryList)
  notify.success(t('common.importSuccess'))
}
function handleExportJson(){
  if(!exportBlocked.value)void downloadSingleConfig('entrylist.json',props.entryList)
}
function downloadCsv(template:boolean){
  if(!template&&exportBlocked.value)return
  const link=document.createElement('a')
  link.href=URL.createObjectURL(new Blob(['\ufeff',template?csvTemplate:encodeCSV(props.entryList)],{type:'text/csv;charset=utf-8;'}))
  link.download=template?'entrylist-template.csv':'entrylist.csv'
  link.click()
  URL.revokeObjectURL(link.href)
}
</script>

<style scoped>
.entry-toolbar {
  display: grid;
  gap: 10px;
  grid-template-columns: minmax(0, 1fr) minmax(200px, 26%) auto;
  border-top: 1px solid var(--win11-border);
  padding-top: 16px;
}

.sort-controls { display: flex; gap: 6px; }
.sort-controls .win11-button { height: 40px; padding: 0 11px; }
.list-summary {
  margin: 12px 0;
  color: var(--win11-text-secondary);
  font-size: var(--type-caption);
}
.list-summary > span { margin-right: auto; }

@container (max-width: 620px) {
  .entry-toolbar { grid-template-columns: minmax(0, 1fr) auto; }
  .entry-toolbar > :first-child { grid-column: 1 / -1; }
}

.entries-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(min(100%, 318px), 1fr));
  gap: 12px;
  align-items: start;
}

.win11-entry-card {
  @apply p-4 rounded-lg;
  @apply bg-win11-surface border border-win11-border;
  @apply transition-all duration-200;
}

.win11-entry-card:hover {
  @apply border-win11-accent/50;
}

.win11-entry-card.is-selected {
  @apply border-win11-accent bg-win11-accent/5;
}

.entry-card-header {
  @apply flex items-center gap-3 mb-3;
}

.team-info {
  @apply flex-1 flex flex-col gap-1 min-w-0;
  overflow-wrap: anywhere;
}

.team-name {
  @apply font-semibold text-win11-text;
  @apply cursor-pointer hover:text-win11-accent;
}

.team-name-input {
  @apply h-8 text-sm w-full bg-win11-control-bg rounded px-1;
}

.race-number {
  @apply font-mono font-bold;
  color: var(--config-accent);
}

.car-model-badge {
  @apply text-xs px-2 py-0.5 rounded;
  @apply bg-win11-control-bg text-win11-text-secondary;
}

.entry-actions {
  @apply flex items-center gap-1;
}

.drivers-list {
  @apply space-y-2;
}

.win11-driver-expand-btn {
  @apply w-full flex items-center gap-2 p-2 rounded cursor-pointer;
  @apply bg-win11-control-bg hover:bg-win11-control-hover-bg;
  @apply text-win11-text-secondary text-sm;
  @apply transition-all duration-200;
}

.driver-count-badge {
  @apply w-5 h-5 rounded-full bg-win11-accent/20 text-win11-accent text-xs font-bold;
  @apply flex items-center justify-center;
}

.driver-count-label {
  @apply flex-1 text-left;
}

.expand-icon {
  @apply w-4 h-4 transition-transform duration-200;
}

.expand-icon.expanded {
  @apply rotate-180;
}

.health-badge {
  @apply w-5 h-5 rounded-full bg-amber-500/20 text-amber-500;
  @apply flex items-center justify-center;
}

.drivers-list-detail {
  @apply space-y-2 mt-2;
}

.win11-driver-item {
  @apply grid items-center gap-2 p-2 rounded;
  grid-template-columns: auto minmax(0,1fr) auto;
  @apply bg-win11-control-bg text-win11-text;
  @apply cursor-pointer hover:bg-win11-control-hover-bg;
}

.category-pill {
  @apply text-xs px-2 py-0.5 rounded-full font-semibold;
}

.category-pill.cat-3 { @apply bg-yellow-500/20 text-yellow-400; }
.category-pill.cat-2 { @apply bg-yellow-400/20 text-yellow-300; }
.category-pill.cat-1 { @apply bg-gray-400/20 text-gray-300; }
.category-pill.cat-0 { @apply bg-amber-600/20 text-amber-400; }

.driver-name {
  @apply text-sm;
  overflow-wrap: anywhere;
}

.win11-driver-item .win11-icon-btn { grid-area: 1 / 3 / 3; }

.driver-id {
  grid-column: 1 / 3;
  overflow-wrap: anywhere;
  @apply text-xs font-mono text-win11-text-secondary;
}

.win11-driver-item.has-issue {
  @apply border border-amber-500/30 bg-amber-500/5;
}

.win11-add-driver-btn {
  @apply w-full flex items-center justify-center gap-2 p-2 mt-2 rounded;
  @apply border border-dashed border-win11-border text-win11-text-secondary;
  @apply hover:border-win11-accent hover:text-win11-accent;
  @apply transition-all duration-200;
}

.win11-empty-state {
  @apply flex flex-col items-center justify-center py-12;
  @apply text-center;
}

.entry-io-section {
  @apply space-y-3;
}

.entry-io-section-title {
  @apply text-sm font-semibold text-win11-text-secondary uppercase tracking-wide;
  @apply px-1;
}

.entry-io-row, .import-counts {display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:12px}
.entry-picker,.import-summary {display:grid;gap:7px;padding:14px;border:1px solid var(--win11-border);border-radius:8px;background:var(--win11-control-bg)}
.entry-picker {position:relative;text-align:center;cursor:pointer;font-weight:600}
.entry-picker small,.import-counts span {color:var(--win11-text-secondary);font-size:var(--type-caption);font-weight:400}
.entry-picker:hover,.entry-picker:focus-within {border-color:var(--win11-accent)}
.entry-picker input {position:absolute;inset:0;width:100%;height:100%;opacity:0;cursor:pointer}
.import-summary {margin:14px 0;gap:12px;overflow-wrap:anywhere;font-size:var(--type-body)}
.import-counts {grid-template-columns:repeat(3,minmax(0,1fr))}
.import-counts b {display:block;color:var(--win11-text);font-size:18px}
.entry-io-export-row {
  @apply flex gap-3 flex-wrap;
}

.entry-io-export-item {
  @apply flex flex-col items-center gap-1.5 flex-1 min-w-[120px];
}

.entry-io-export-hint {
  @apply text-xs text-win11-text-secondary font-medium uppercase;
}

.csv-info-alert {
  @apply mb-4;
}

.win11-file-input {
  @apply w-full p-4 rounded-lg;
  @apply bg-transparent border-none text-win11-text;
  @apply file:mr-3 file:py-1 file:px-3 file:rounded file:border-0;
  @apply file:text-sm file:font-medium file:text-win11-text file:bg-win11-control-hover-bg;
  @apply file:cursor-pointer file:transition-colors file:duration-150;
  @apply hover:file:bg-win11-surface;
}

.win11-checkbox {
  @apply w-4 h-4 rounded border-2 border-win11-border;
  @apply checked:bg-win11-accent checked:border-win11-accent;
  @apply focus:ring-2 focus:ring-win11-accent/50;
}

.win11-view-toggle {
  @apply flex items-center gap-1 p-1 rounded-lg bg-win11-control-bg;
}

.view-toggle-btn {
  @apply w-8 h-8 rounded-md flex items-center justify-center;
  @apply text-win11-text-secondary hover:text-win11-text hover:bg-win11-surface;
  @apply transition-all duration-200;
}

.view-toggle-btn.active {
  @apply bg-win11-surface;
  color: var(--config-accent);
}

.win11-button.is-active {
  @apply bg-amber-500/20 text-amber-500 border-amber-500/30;
}

.win11-button.warning {
  @apply bg-amber-500/10 text-amber-500 border border-amber-500/20;
}

.win11-icon-btn {
  @apply w-8 h-8 rounded-md flex items-center justify-center;
  @apply text-win11-text-secondary hover:text-win11-text hover:bg-win11-surface-hover;
  @apply transition-all duration-200;
}

.win11-icon-btn.danger {
  @apply text-win11-text-secondary hover:text-red-500 hover:bg-red-500/10;
}

:global(.light .category-pill.cat-3) { @apply bg-yellow-100 text-yellow-800; }
:global(.light .category-pill.cat-2) { @apply bg-yellow-50 text-yellow-700; }
:global(.light .category-pill.cat-1) { @apply bg-gray-100 text-gray-600; }
:global(.light .category-pill.cat-0) { @apply bg-amber-100 text-amber-800; }
</style>
