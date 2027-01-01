<template>
  <div class="settings-form config-stack">
    <ConfigSection icon="server" :title="t('workspace.basic')">
      <template #aside><span class="config-status">{{ accessSummary }}</span></template>
      <div class="config-fields three">
        <div class="config-field">
          <label for="serverName">{{ t('form.serverName') }}</label>
          <Win11Input v-model="settings.serverName" id="serverName" :placeholder="t('placeholder.pleaseInput')" :hint="serverNameHint" />
        </div>
        <div class="config-field">
          <label>{{ t('form.carGroup') }}</label>
          <Win11Select v-model="settings.carGroup" :options="carGroupOptions" :hint="carGroupHint" />
        </div>
        <div class="config-field">
          <label for="maxCarSlots">{{ t('form.maxCarSlots') }}</label>
          <Win11Input v-model.number="settings.maxCarSlots" id="maxCarSlots" type="number" :min="1" :hint="maxCarSlotsHint" />
          <button class="underline text-xs" v-if="cap && settings.maxCarSlots>cap" @click="settings.maxCarSlots=cap">{{tr('使用赛道上限','Use track maximum')}}</button>
        </div>
      </div>
      <div class="config-fields three">
        <div class="config-field">
          <label for="password">{{ t('form.password') }}</label>
          <Win11Input v-model="settings.password" id="password" type="password" show-password-toggle :placeholder="t('common.optional')" :hint="passwordHint" />
        </div>
        <div class="config-field">
          <label for="adminPassword">{{ t('form.adminPassword') }}</label>
          <Win11Input v-model="settings.adminPassword" id="adminPassword" type="password" show-password-toggle :placeholder="t('common.optional')" :hint="adminPasswordHint" />
        </div>
        <div class="config-field">
          <label for="spectatorPassword">{{ t('form.spectatorPassword') }}</label>
          <Win11Input v-model="settings.spectatorPassword" id="spectatorPassword" type="password" show-password-toggle :placeholder="t('common.optional')" :hint="spectatorPasswordHint" />
        </div>
      </div>
    </ConfigSection>

    <ConfigSection icon="shield" :title="t('form.ratingRequirements')">
      <div class="config-fields three">
        <div class="config-field">
          <label>{{ t('form.trackMedalsRequirement') }}</label>
          <Win11Select v-model="settings.trackMedalsRequirement" :options="medalOptions" :hint="trackMedalsHint" />
        </div>
        <div class="config-field">
          <label for="safetyRatingRequirement">{{ t('form.safetyRatingRequirement') }}</label>
          <Win11Input v-model.number="settings.safetyRatingRequirement" id="safetyRatingRequirement" type="number" :min="-1" :max="99" :hint="safetyRatingHint" />
        </div>
        <div class="config-field">
          <label for="racecraftRatingRequirement">{{ t('form.racecraftRatingRequirement') }}</label>
          <Win11Input v-model.number="settings.racecraftRatingRequirement" id="racecraftRatingRequirement" type="number" :min="-1" :max="99" :hint="racecraftRatingHint" />
        </div>
      </div>
    </ConfigSection>

    <ConfigSection icon="controls" :title="t('form.raceOptions')">
      <div class="config-fields">
        <div class="config-field">
          <label>{{tr('编队圈类型','Formation lap type')}}</label>
          <Win11Select v-model="settings.formationLapType" :options="[{value:3,label:tr('标准编队 · 位置引导','Standard · position guidance')},{value:0,label:tr('传统限速','Legacy limiter')},{value:1,label:tr('自由编队 · 仅私服','Free · private only')}]" />
        </div>
        <div v-if="settings.centralEntryListPath"><label>centralEntryListPath</label>
          <Win11Input v-model="settings.centralEntryListPath" />
          <button class="underline" @click="settings.centralEntryListPath=''">{{tr('清空外部路径','Clear external path')}}</button>
        </div>
      </div>
      <p class="config-caption my-3" v-if="configs.entryList.entries.length">{{tr('参赛名单中的车手可绕过评分要求。','Listed drivers bypass rating requirements.')}}</p>
      <div class="config-switches">
        <ConfigToggle
          v-for="key in toggles"
          :key="key"
          v-model="settings[key]"
          :label="t('form.' + key)"
          :description="getFieldDescription('settings', key)"
        />
      </div>
    </ConfigSection>
  </div>
</template>

<script setup lang="ts">
import ConfigSection from './ConfigSection.vue'
import ConfigToggle from './ConfigToggle.vue'
import { computed } from 'vue'
import { capacity } from '../utils/configCheck'
import { tr } from '../i18n'
import type { Settings, AllConfigs } from '../types/configuration'
import { CAR_GROUPS } from '../types/defaults'
import { t, useFieldDescription, getFieldDescription } from '../i18n'
import { Win11Input, Win11Select } from './win11'

const props = defineProps<{
  configs: AllConfigs
  settings: Settings
}>()

const serverNameHint = useFieldDescription('settings', 'serverName')
const passwordHint = useFieldDescription('settings', 'password')
const adminPasswordHint = useFieldDescription('settings', 'adminPassword')
const spectatorPasswordHint = useFieldDescription('settings', 'spectatorPassword')
const carGroupHint = useFieldDescription('settings', 'carGroup')
const cap=computed(()=>capacity(props.configs))
const maxCarSlotsHint = computed(() => cap.value ? tr('赛道最大车位 ', 'Maximum track slots ') + cap.value : '')

const trackMedalsHint = useFieldDescription('settings', 'trackMedalsRequirement')
const safetyRatingHint = useFieldDescription('settings', 'safetyRatingRequirement')
const racecraftRatingHint = useFieldDescription('settings', 'racecraftRatingRequirement')

const carGroupOptions = computed(() =>
  CAR_GROUPS.map(group => ({ label: group, value: group }))
)

const accessSummary = computed(() => {
  const parts = []
  if(props.configs.entryList.forceEntryList) parts.push(tr('仅限名单','Entry list only'))
  if (props.settings.password) parts.push(t('settingsPage.passwordProtected'))
  if (props.settings.trackMedalsRequirement > 0) parts.push(t('settingsPage.medalRestricted'))
  if (props.settings.safetyRatingRequirement >= 0) parts.push(t('settingsPage.ratingRestricted'))
  if (props.settings.racecraftRatingRequirement >= 0) parts.push(t('workspace.racecraft'))
  return parts.length ? parts.join(' · ') : t('settingsPage.openAccess')
})

const medalOptions = computed(() => [
  { label: t('common.none'), value: 0 },
  { label: `1 ${t('common.medal')}`, value: 1 },
  { label: `2 ${t('common.medals')}`, value: 2 },
  { label: `3 ${t('common.medals')}`, value: 3 }
])

const toggles = [
  'isRaceLocked', 'isLockedPrepPhase', 'shortFormationLap', 'allowAutoDQ',
  'ignorePrematureDisconnects', 'randomizeTrackWhenEmpty', 'dumpLeaderboards', 'dumpEntryList'
] as const
</script>
