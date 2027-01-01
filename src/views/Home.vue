<template>
  <div class="win11-app">
    <slot name="titlebar"><TitleBar /></slot>
    <div class="win11-body">
      <aside class="win11-sidebar">
        <nav class="win11-sidebar-nav">
          <div
            v-for="item in navItems"
            :key="item.id"
            role="button"
            tabindex="0"
            :aria-current="activeTab === item.id ? 'page' : undefined"
            @keydown.enter.prevent="activeTab = item.id"
            @keydown.space.prevent="activeTab = item.id"
            :class="['win11-sidebar-item', activeTab === item.id ? 'active' : '']"
            @click="activeTab = item.id"
          >
            <TechIcons :name="item.icon" />
            <span>{{ item.label }}</span>
            <span v-if="pageIssues(item.id).length" class="ml-auto text-xs font-semibold" :style="{color:pageIssues(item.id).some(i=>!i.warning)?'#df4545':'var(--win11-warning-text)'}" :title="pageIssues(item.id)[0].message">
              {{ pageIssues(item.id).length }}
            </span>
          </div>
        </nav>

        <div class="win11-sidebar-footer">
          <PresetQuickPanel
            :presets="sortedPresets"
            :active-preset-name="activePresetName"
            :is-dirty="isDirty"
            :busy="busy"
            @select="requestApplyPreset"
            @save-active="openUpdateConfirm"
            @save-as="openSaveAs"
            @manage="managerVisible = true"
          />
        </div>
      </aside>

      <main class="win11-main">
        <header class="win11-header" :class="{ compact: activeTab !== 'deploy' }">
          <div class="win11-header-content">
            <div>
              <h2 class="win11-header-title">{{ currentNavTitle }}</h2>
              <p class="win11-header-subtitle">{{ currentNavDescription }}</p>
            </div>
            <div class="flex items-center gap-3">
              <button class="win11-button secondary" @click="auditOpen=true" :title="tr('检查全部配置','Review all settings')">
                <span class="h-2 w-2 rounded-full" :class="check.errors.length?'bg-red-500':check.warnings.length?'bg-amber-500':'bg-emerald-500'" />
                {{ check.errors.length ? tr('错误','Errors')+' '+check.errors.length : check.warnings.length ? tr('警告','Warnings')+' '+check.warnings.length : tr('配置正常','Checks passed') }}
              </button>
              <button @click="activeTab='deploy'"  class="win11-button secondary" :title="agentTitle" :aria-label="agentTitle">
                <span class="h-2 w-2 rounded-full" :class="agentColors[agentBanner.status]" />
                Agent
                <strong role="alert" style="color:#dc5656" v-if="agentBanner.stopped || agentBanner.degraded">
                  {{ agentBanner.stopped ? (currentLanguage==='zh'?'意外停服':'Unexpected stop') : (currentLanguage==='zh'?'ACC Server 未就绪':'Not ready') }}
                </strong>
              </button>
              <button @click="toggleTheme" class="win11-button secondary">
                <svg v-if="currentTheme === 'dark'" class="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                  <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 3v1m0 16v1m9-9h-1M4 12H3m15.364 6.364l-.707-.707M6.343 6.343l-.707-.707m12.728 0l-.707.707M6.343 17.657l-.707.707M16 12a4 4 0 11-8 0 4 4 0 018 0z" />
                </svg>
                <svg v-else class="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                  <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M20.354 15.354A9 9 0 018.646 3.646 9.003 9.003 0 0012 21a9.003 9.003 0 008.354-5.646z" />
                </svg>
              </button>
              <button @click="toggleLanguage" class="win11-button secondary">
                {{ currentLanguage === 'zh' ? 'EN' : '中文' }}
              </button>
            </div>
          </div>
        </header>

        <div class="win11-content">
          <DeployForm v-show="activeTab === 'deploy'" v-model:configs="configs" @fix-rules="activeTab = $event" />
          <Transition name="fade" mode="out-in">
            <div v-if="activeTab !== 'deploy'" :key="activeTab" class="animate-in config-workspace">
              <div v-if="publicRules" class="check-banner">
                {{ tr('公开服务器会忽略自定义赛事和辅助规则。设置入场密码或关闭大厅注册后生效。','Public servers ignore event and assist rules. Set a join password or disable lobby registration to apply them.') }}
                <button class="underline ml-2" @click="activeTab='settings'">{{ t('nav.settings') }}</button>
              </div>
              <div class="check-banner" v-if="bannerIssues.length">
                <button v-for="(issue,k) in bannerIssues.slice(0,3)" :key="k" class="block text-left" @click="locate(issue)">
                  <b :class="issue.warning?'text-amber-600':'text-red-500'">{{ issue.warning?tr('注意','Note'):tr('错误','Error') }}</b> · {{ issue.message }}
                </button>
                <button class="underline" v-if="bannerIssues.length>3" @click="auditOpen=true">{{tr('查看全部','View all')}}</button>
              </div>
              <SettingsForm :configs="configs" v-if="activeTab === 'settings'" :settings="configs.settings" />
              <ConfigurationForm :configs="configs" v-else-if="activeTab === 'configuration'" :configuration="configs.configuration" />
              <EventForm v-else-if="activeTab === 'event'" :event="configs.event" />
              <EventRulesForm v-else-if="activeTab === 'eventRules'" :configs="configs" />
              <AssistRulesForm v-else-if="activeTab === 'assistRules'" :assistRules="configs.assistRules" />
              <EntryListForm :configs="configs" v-else-if="activeTab === 'entryList'" :entryList="configs.entryList" />
              <BopContainer :teams="configs.entryList.entries" v-else-if="activeTab === 'bop'" v-model:bop="configs.bop" :current-track="configs.event.track" />

              <JsonPreview v-else-if="activeTab === 'preview'" :configs="configs" />
              <About v-else-if="activeTab === 'about'" />
            </div>
          </Transition>
        </div>

        <footer class="win11-footer">
          <div class="flex items-center justify-between text-xs text-win11-text-secondary">
            <span>ACC PITWALL</span>
            <span class="font-mono">v{{ appVersion }}</span>
          </div>
        </footer>
      </main>
    </div>

    <Win11Dialog v-model="auditOpen" :title="tr('配置检查','Configuration checks')" width="min(650px, 92vw)">
      <div class="config-caption mb-3">{{tr('错误','Errors')}} {{check.errors.length}} · {{tr('警告','Warnings')}} {{check.warnings.length}}</div>
      <p v-if="!reviewItems.length">{{ tr('七份配置均已通过当前检查。','All seven configuration files passed the available checks.') }}</p>
      <button v-for="(issue,k) in reviewItems" :key="k" class="check-item" @click="locate(issue)">
        <b :class="issue.warning?'text-amber-600':'text-red-500'">{{navItems.find(n=>n.id===issue.tab)?.label}}</b>
        <span>{{ issue.message }}</span><span>→</span>
      </button>
    </Win11Dialog>
    <PresetManager
      v-model="managerVisible"
      :presets="sortedPresets"
      :active-preset-name="activePresetName"
      :selected-preset-name="selectedPresetName"
      :selected-preset-details="selectedPresetDetails"
      :is-dirty="isDirty"
      :busy="busy"
      :detail-loading="detailLoading"
      @refresh="refreshPresetList"
      @select="handleSelectPreset"
      @apply="requestApplyPreset"
      @save-as="openSaveAs"
      @update-active="openUpdateConfirm"
      @restore-active="restoreConfirmVisible = true"
      @rename="handleRenamePreset"
      @delete="handleDeletePreset"
    />

    <PresetSaveDialog v-model="saveDialogVisible" :configs="configs" :busy="busy" @save="handleSaveAs" />
    <PresetSwitchGuardDialog
      v-model="switchGuardVisible"
      :has-active-preset="Boolean(activePresetName)"
      :target-name="pendingSwitchName || ''"
      :busy="busy"
      @save-switch="saveThenSwitch"
      @discard-switch="discardThenSwitch"
      @cancel="cancelSwitch"
    />

    <Win11Dialog v-model="updateConfirmVisible" :title="t('preset.updateDialogTitle')" width="min(620px, calc(100vw - 32px))" :z-index="3150">
      <PresetDiffPanel :diff="updateDiff" :title="t('preset.savedToCurrent')" />
      <template #footer>
        <Win11Button variant="secondary" :disabled="busy" @click="updateConfirmVisible = false">{{ t('common.cancel') }}</Win11Button>
        <Win11Button variant="primary" :loading="busy" @click="confirmUpdateActive">{{ t('preset.saveChanges') }}</Win11Button>
      </template>
    </Win11Dialog>

    <Win11Dialog v-model="restoreConfirmVisible" :title="t('preset.restoreDialogTitle')" width="min(500px, calc(100vw - 32px))" :z-index="3150">
      <p class="dialog-copy">{{ t('preset.restoreConfirm').replace('{name}', activePresetName || '') }}</p>
      <template #footer>
        <Win11Button variant="secondary" :disabled="busy" @click="restoreConfirmVisible = false">{{ t('common.cancel') }}</Win11Button>
        <Win11Button variant="danger" :loading="busy" @click="confirmRestoreActive">{{ t('preset.restoreSaved') }}</Win11Button>
      </template>
    </Win11Dialog>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import TechIcons from '../components/TechIcons.vue'
import TitleBar from '../components/TitleBar.vue'
import SettingsForm from '../components/SettingsForm.vue'
import ConfigurationForm from '../components/ConfigurationForm.vue'
import EventForm from '../components/EventForm.vue'
import EventRulesForm from '../components/EventRulesForm.vue'
import AssistRulesForm from '../components/AssistRulesForm.vue'
import EntryListForm from '../components/EntryListForm.vue'
import BopContainer from '../components/bop/BopContainer.vue'
import { agentBanner } from '../composables/agentSession'
import DeployForm from './DeployForm.vue'
import JsonPreview from './JsonPreview.vue'
import About from './About.vue'
import PresetManager from '../components/PresetManager.vue'
import PresetQuickPanel from '../components/preset/PresetQuickPanel.vue'
import PresetSaveDialog from '../components/preset/PresetSaveDialog.vue'
import PresetSwitchGuardDialog from '../components/preset/PresetSwitchGuardDialog.vue'
import PresetDiffPanel from '../components/preset/PresetDiffPanel.vue'
import { Win11Button, Win11Dialog, notify } from '../components/win11'
import { usePresetWorkspace } from '../composables/usePresetWorkspace'
import { inspect, isPublic, type Issue } from '../utils/configCheck'
import { tr } from '../i18n'
import type { AllConfigs } from '../types/configuration'
import {
  defaultConfiguration,
  defaultSettings,
  defaultEvent,
  defaultEventRules,
  defaultAssistRules,
  defaultEntryList,
  defaultBop
} from '../types/defaults'
import { buildConfigDiff } from '../utils/configDiff'
import { useLanguage, useTheme, t, currentLanguage as languageRef } from '../i18n'

const agentColors = {
  offline: 'bg-gray-400', connecting: 'bg-amber-500', online: 'bg-emerald-500', error: 'bg-red-500'
}
const agentTitle = computed(() => ['Agent', agentBanner.value.name, agentBanner.value.label].filter(Boolean).join(' · '))
const appVersion = __APP_VERSION__
const { currentLanguage, toggleLanguage } = useLanguage()
const { currentTheme, toggleTheme } = useTheme()

const props = defineProps<{ initialConfigs?: AllConfigs }>()
const activeTab = defineModel<string>('activeTab', { default: 'settings' })
const configs = ref<AllConfigs>(props.initialConfigs ?? {
  settings: defaultSettings(),
  configuration: defaultConfiguration(),
  event: defaultEvent(),
  eventRules: defaultEventRules(),
  assistRules: defaultAssistRules(),
  entryList: defaultEntryList(),
  bop: defaultBop()
})

const check = computed(()=>inspect(configs.value))
const auditOpen = ref(false)
const pageIssues = (id:string) => check.value.issues.filter(i=>i.tab===id)
const reviewItems = computed(()=>[...check.value.issues].sort((a,b)=>Number(a.warning)-Number(b.warning)))
const bannerIssues=computed(()=>pageIssues(activeTab.value).filter(i=>activeTab.value!=='eventRules'||i.field==='crew'))
const publicRules = computed(()=>isPublic(configs.value) && ['eventRules','assistRules'].includes(activeTab.value))
function locate(issue:Issue) {
  auditOpen.value=false
  activeTab.value=issue.tab
  setTimeout(()=>{
    const field=issue.field && document.getElementById(issue.field)
    if(field) {field.focus();field.scrollIntoView({block:'center'})}
    else document.querySelector('.win11-content')?.scrollTo(0,0)
  },420)
}
const workspace = usePresetWorkspace(configs)
const {
  sortedPresets,
  activePresetName,
  baseline,
  isDirty,
  selectedPresetName,
  selectedPresetDetails,
  busy,
  detailLoading
} = workspace

const managerVisible = ref(false)
const saveDialogVisible = ref(false)
const switchGuardVisible = ref(false)
const updateConfirmVisible = ref(false)
const restoreConfirmVisible = ref(false)
const pendingSwitchName = ref<string | null>(null)
const saveBeforeSwitch = ref(false)

const updateDiff = computed(() => buildConfigDiff(baseline.value, configs.value))

const navItems = computed(() => [
  { id: 'settings', label: t('nav.settings'), icon: 'SettingsIcon', description: t('workspace.server') },
  { id: 'configuration', label: t('nav.configuration'), icon: 'NetworkIcon', description: t('networkPage.subtitle') },
  { id: 'event', label: t('nav.event'), icon: 'EventIcon', description: t('workspace.event') },
  { id: 'eventRules', label: t('nav.eventRules'), icon: 'RulesIcon', description: t('eventRulesPage.subtitle') },
  { id: 'assistRules', label: t('nav.assistRules'), icon: 'AssistIcon', description: t('workspace.assist') },
  { id: 'entryList', label: t('nav.entryList'), icon: 'GridIcon', description: t('workspace.entries') },
  { id: 'bop', label: t('nav.bop'), icon: 'BalanceIcon', description: t('workspace.bop') },
  { id: 'deploy', label: t('nav.deploy'), icon: 'RocketIcon', description: 'Pit Wall Agent' },
  { id: 'preview', label: t('nav.jsonPreview'), icon: 'CodeIcon', description: t('previewPage.subtitle') },
  { id: 'about', label: t('nav.about'), icon: 'InfoIcon', description: t('aboutPage.subtitle') }
])

const currentNavTitle = computed(() => navItems.value.find(nav => nav.id === activeTab.value)?.label || '')
const currentNavDescription = computed(() => navItems.value.find(nav => nav.id === activeTab.value)?.description || '')

function syncDocumentTitle() {
  const title = `${t('title.main')} v${appVersion}`
  document.title = title
  if (typeof window !== 'undefined' && window.__TAURI__) {
    void import('@tauri-apps/api/window').then(({ getCurrentWindow }) => void getCurrentWindow().setTitle(title))
  }
}

function errorMessage(error: unknown) {
  const message=error instanceof Error?error.message:typeof error==='string'?error:t('common.error')
  if(currentLanguage.value==='zh'||!/[\u4e00-\u9fff]/.test(message))return message
  if(/冲突|已存在/.test(message))return 'A preset already uses this filename.'
  if(message.includes('不能为空'))return 'Enter a preset name.'
  if(/解析|序列化/.test(message))return 'Check the preset file format.'
  return 'Check the preset folder, file permissions and available disk space.'

}

async function refreshPresetList() {
  try {
    await workspace.refreshPresets()
  } catch (error) {
    notify.error(`${t('preset.errLoadList')}: ${errorMessage(error)}`)
  }
}

async function handleSelectPreset(name: string) {
  try {
    await workspace.selectPreset(name)
  } catch (error) {
    notify.error(`${t('preset.errLoad')}: ${errorMessage(error)}`)
  }
}

async function applyPreset(name: string) {
  try {
    const { migrations } = await workspace.applyPreset(name)
    const note = migrations.length ? tr(' · 已更新旧赛道名 ', ' · Updated legacy tracks ') + migrations.join(', ') : ''
    notify.success(t('preset.successLoaded') + ' · ' + name + note)
    managerVisible.value = false
    return true
  } catch (error) {
    notify.error(`${t('preset.errLoad')}: ${errorMessage(error)}`)
    return false
  }
}

async function requestApplyPreset(name: string) {
  if (!name || name === activePresetName.value && !isDirty.value) return
  if (isDirty.value) {
    pendingSwitchName.value = name
    switchGuardVisible.value = true
    return
  }
  await applyPreset(name)
}

function cancelSwitch() {
  switchGuardVisible.value = false
  pendingSwitchName.value = null
}

async function discardThenSwitch() {
  const target = pendingSwitchName.value
  if (!target) return cancelSwitch()
  if (await applyPreset(target)) cancelSwitch()
}

async function saveThenSwitch() {
  if (!pendingSwitchName.value) return cancelSwitch()
  if (!activePresetName.value) {
    saveBeforeSwitch.value = true
    switchGuardVisible.value = false
    saveDialogVisible.value = true
    return
  }

  try {
    await workspace.updateActive()
    const target = pendingSwitchName.value
    if (target && await applyPreset(target)) cancelSwitch()
  } catch (error) {
    notify.error(`${t('preset.errUpdate')}: ${errorMessage(error)}`)
  }
}

function openSaveAs() {
  saveBeforeSwitch.value = false
  saveDialogVisible.value = true
}

async function handleSaveAs(payload: { name: string; description: string }) {
  try {
    await workspace.saveAs(payload.name, payload.description)
    notify.success(t('preset.successSaved'))
    saveDialogVisible.value = false
    if (saveBeforeSwitch.value && pendingSwitchName.value) {
      const target = pendingSwitchName.value
      saveBeforeSwitch.value = false
      if (await applyPreset(target)) cancelSwitch()
    }
  } catch (error) {
    notify.error(`${t('preset.errSave')}: ${errorMessage(error)}`)
  }
}

function openUpdateConfirm() {
  if (activePresetName.value && isDirty.value) updateConfirmVisible.value = true
}

async function confirmUpdateActive() {
  try {
    await workspace.updateActive()
    updateConfirmVisible.value = false
    notify.success(t('preset.successUpdated'))
  } catch (error) {
    notify.error(`${t('preset.errUpdate')}: ${errorMessage(error)}`)
  }
}

async function confirmRestoreActive() {
  try {
    await workspace.restoreActive()
    restoreConfirmVisible.value = false
    notify.success(t('preset.successRestored'))
  } catch (error) {
    notify.error(`${t('preset.errRestore')}: ${errorMessage(error)}`)
  }
}

async function handleRenamePreset(payload: { name: string; description: string }) {
  try {
    await workspace.renameSelected(payload.name, payload.description)
    notify.success(t('preset.successRenamed'))
  } catch (error) {
    notify.error(`${t('preset.errRename')}: ${errorMessage(error)}`)
  }
}

async function handleDeletePreset() {
  const name = selectedPresetName.value
  if (!name) return
  const confirmed = await notify.confirm({
    title: t('preset.deleteDialogTitle'),
    message: t('preset.confirmDelete').replace('{name}', name),
    confirmText: t('common.delete'),
    cancelText: t('common.cancel'),
    type: 'warning'
  })
  if (!confirmed) return

  try {
    await workspace.deleteSelected()
    notify.success(t('preset.successDeleted'))
  } catch (error) {
    notify.error(`${t('preset.errDelete')}: ${errorMessage(error)}`)
  }
}

onMounted(async () => {
  syncDocumentTitle()
  await refreshPresetList()
})

watch(languageRef, syncDocumentTitle)
</script>

<style src="./configWorkspace.css"></style>

<style scoped>
.win11-sidebar:has(.quick-switch .is-open) { z-index: 1; }
.win11-header.compact { padding-block: 16px; }
.win11-header.compact .win11-header-subtitle { font-size: 13px; }
.win11-content:has(.config-workspace) { padding-block: 20px; }

.win11-app{display:flex;flex-direction:column;height:100vh;font-family:'Segoe UI Variable','Segoe UI',system-ui,-apple-system,sans-serif;background:var(--win11-bg);border:none;box-shadow:none;border-radius:0;overflow:hidden}.win11-body{display:flex;flex:1;overflow:hidden}.win11-sidebar{width:16rem;display:flex;flex-direction:column;background:var(--win11-surface);border-right:1px solid var(--win11-border);backdrop-filter:blur(20px)}.win11-sidebar-nav{min-height:0;flex:1;padding:1rem 0;overflow-y:auto}.win11-sidebar-footer{flex-shrink:0;padding:14px 16px;border-top:1px solid var(--win11-border)}.win11-main{flex:1;display:flex;flex-direction:column;overflow:hidden}.win11-header{padding:1.5rem 2rem;border-bottom:1px solid var(--win11-border);background:var(--win11-surface)}.win11-header-content{display:flex;align-items:center;justify-content:space-between}.win11-header-title{font-size:var(--type-page);font-weight:var(--weight-emphasis);color:var(--win11-text);margin-bottom:.25rem}.win11-header-subtitle{font-size:var(--type-body);color:var(--win11-text-secondary)}.win11-content{flex:1;overflow:auto;padding:2rem;background:var(--win11-bg)}.win11-footer{padding:.75rem 2rem;border-top:1px solid var(--win11-border);background:var(--win11-surface)}.win11-button{height:2.25rem;padding:0 1rem;border-radius:.375rem;font-weight:var(--weight-emphasis);font-size:var(--type-body);display:inline-flex;align-items:center;justify-content:center;gap:.5rem;transition:all .15s;cursor:pointer;border:none}.win11-button.secondary{background:var(--win11-control-bg);color:var(--win11-text)}.win11-button.secondary:hover{background:var(--win11-control-hover-bg)}.dialog-copy{margin:0;line-height:1.6;color:var(--win11-text-secondary)}.fade-enter-active,.fade-leave-active{transition:opacity .2s ease}.fade-enter-from,.fade-leave-to{opacity:0}.animate-in{animation:fadeIn .2s ease-out}@keyframes fadeIn{from{opacity:0;transform:translateY(8px)}to{opacity:1;transform:translateY(0)}}
@media (max-width: 1050px), (max-height: 800px) {
  .win11-header, .win11-content { padding: 16px 20px; }
  .win11-header-content { gap: 8px; flex-wrap: wrap; }
}
</style>

<style scoped>
.check-banner {padding:12px 16px;border:1px solid var(--win11-border);border-radius:8px;margin-bottom:14px;background:var(--win11-surface);overflow-wrap:anywhere;font-size:var(--type-body);line-height:1.8}
.check-item {display:grid;grid-template-columns: 24% 1fr auto;width:100%;gap:12px;text-align:left;border-top:1px solid var(--win11-border);padding:14px 6px;overflow-wrap:anywhere}
.check-item:hover {background:var(--win11-control-bg)}
</style>
