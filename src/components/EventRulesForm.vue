<template>
  <div class="event-rules-form config-stack">
    <ConfigSection icon="flag" :title="t('workspace.qualifying')">
      <template #aside>
        <span class="config-status">
          {{ hasStops ? t('eventRulesPage.summaryStops').replace('{count}', String(eventRules.mandatoryPitstopCount)).replace(/^1 mandatory stops/,'1 mandatory stop') : t('eventRulesPage.summaryNoStops') }}
        </span>
      </template>
      <div class="config-fields three">
        <div class="config-field">
          <label>{{ t('eventRulesPage.qualifyingStanding') }}</label>
          <Win11Select v-model="eventRules.qualifyStandingType" :options="qualifyingOptions" :error="check.fields.qualifyStandingType" :hint="t('eventRulesPage.qualifyingGroupDescription')" />
        </div>
        <div class="config-field">
          <label for="stops">{{ t('eventRulesPage.mandatoryStops') }}</label>
          <Win11Input id="stops" :model-value="eventRules.mandatoryPitstopCount" type="number" strict-number :min="0" :error="check.fields.mandatoryPitstopCount" :hint="stopsHint" @update:model-value="setStops" />
        </div>
        <div class="config-field">
          <label for="pit-window">{{ t('eventRulesPage.pitWindowMinutes') }}</label>
          <div>
            <div class="pit-window">
              <Win11Input
                id="pit-window"
                :model-value="pitWindowMinutes"
                :placeholder="t('eventRulesPage.unlimitedHint')"
                type="number" strict-number :min="0" step="any"
                :disabled="eventRules.mandatoryPitstopCount !== 1 && eventRules.pitWindowLengthSec === -1"
                @update:model-value="setPitWindow"
              />
              <button v-if="eventRules.pitWindowLengthSec !== -1" @click="eventRules.pitWindowLengthSec = -1">
                {{ t('eventRulesPage.unlimited') }}
              </button>
            </div>
            <p v-if="check.fields.pitWindowLengthSec" class="win11-error">{{ check.fields.pitWindowLengthSec }}</p>
            <p v-else class="config-caption mt-1">{{ pitWindowHint }}</p>
          </div>
        </div>
      </div>
    </ConfigSection>

    <ConfigSection icon="team" :title="t('eventRulesPage.driverGroup')">
      <template #aside>
        <button v-if="eventRules.driverStintTimeSec !== -1 || eventRules.maxTotalDrivingTime !== -1"
          class="clear-limits" @click="clearLimits">{{ t('eventRulesPage.clearLimits') }}</button>
      </template>
      <div class="config-fields four">
        <div class="config-field">
          <label for="maxDriversCount">{{ t('eventRulesPage.maxDrivers') }}</label>
          <Win11Input
            id="maxDriversCount"
            type="number" strict-number :min="1"
            :error="check.fields.maxDriversCount"
            :model-value="eventRules.maxDriversCount"
            :hint="t('eventRulesPage.maxDriversHint')"
            @update:model-value="setDrivers"
          />
        </div>
        <div class="config-field">
          <label for="driverStintTimeSec">{{ t('eventRulesPage.stintMinutes') }}</label>
          <Win11Input
            id="driverStintTimeSec"
            type="number" strict-number :min="0" step="any" :placeholder="t('eventRulesPage.unlimitedHint')"
            :error="check.fields.driverStintTimeSec"
            :model-value="stintMinutes"
            :hint="durationHint(eventRules.driverStintTimeSec)"
            @update:model-value="eventRules.driverStintTimeSec = toSeconds($event)"
          />
        </div>
        <div class="config-field">
          <label for="maxTotalDrivingTime">{{ t('eventRulesPage.totalDrivingMinutes') }}</label>
          <Win11Input
            id="maxTotalDrivingTime"
            type="number" strict-number :min="0" step="any" :placeholder="t('eventRulesPage.unlimitedHint')"
            :error="check.fields.maxTotalDrivingTime"
            :model-value="totalMinutes"
            :hint="durationHint(eventRules.maxTotalDrivingTime)"
            @update:model-value="eventRules.maxTotalDrivingTime = toSeconds($event)"
          />
        </div>
        <div class="config-field">
          <label for="tyreSetCount">{{ t('eventRulesPage.tyreSets') }}</label>
          <Win11Input
            id="tyreSetCount"
            type="number" strict-number :min="0"
            :error="check.fields.tyreSetCount"
            :model-value="eventRules.tyreSetCount"
            :hint="t('eventRulesPage.tyreSetsHint')"
            @update:model-value="eventRules.tyreSetCount = integer($event, eventRules.tyreSetCount)"
          />
        </div>
      </div>
      <div class="race-check" aria-live="polite">
        <div v-for="plan in check.plans" :key="plan.label" class="race-plan">
          <strong>{{ plan.label }} · {{ raceTime(plan.seconds) }}</strong>
          <span>{{ t('eventRulesPage.withOvertime') }} <b>{{ raceTime(plan.budget) }}</b></span>
          <span>{{ t('eventRulesPage.perDriver') }} <b>{{ raceTime(plan.perDriver) }}</b></span>
        </div>
        <p v-if="check.plans.length" class="config-caption">
          {{ t('eventRulesPage.estimateNote') }}
          <template v-if="eventRules.maxDriversCount > 1 && eventRules.maxTotalDrivingTime > 0">{{ t('eventRulesPage.smallCrew') }}</template>
        </p>
        <p v-if="crew.length" class="config-caption">{{tr('实际车队人数','Actual team sizes')}} · {{crew.join(' / ')}}</p>
        <p v-for="message in generalErrors"  :key="message" class="rule-error">{{ message }}</p>
        <p v-for="message in check.warnings" :key="message" class="rule-warning">{{ message }}</p>
      </div>
    </ConfigSection>

    <ConfigSection icon="fuel" :title="t('eventRulesPage.requirementsGroup')">
      <div class="config-switches">
        <ConfigToggle
          :label="t('form.isRefuellingAllowedInRace')"
          :description="t('eventRulesPage.refuellingAllowedDescription')"
          :model-value="eventRules.isRefuellingAllowedInRace"
          @update:model-value="setRefuelling(Boolean($event))"
        />
        <ConfigToggle
          :label="t('form.isRefuellingTimeFixed')"
          :description="eventRules.isRefuellingAllowedInRace ? t('eventRulesPage.fixedRefuellingDescription') : t('eventRulesPage.requiresRefuelling')"
          :model-value="eventRules.isRefuellingTimeFixed"
          :disabled="!eventRules.isRefuellingAllowedInRace"
          @update:model-value="eventRules.isRefuellingTimeFixed = Boolean($event)"
        />
        <ConfigToggle
          :label="t('form.isMandatoryPitstopRefuellingRequired')"
          :description="refuelDescription"
          :model-value="eventRules.isMandatoryPitstopRefuellingRequired"
          :disabled="!canRefuel && !eventRules.isMandatoryPitstopRefuellingRequired"
          @update:model-value="eventRules.isMandatoryPitstopRefuellingRequired = Boolean($event)"
        />
        <ConfigToggle
          :label="t('form.isMandatoryPitstopTyreChangeRequired')"
          :description="hasStops ? t('eventRulesPage.mandatoryTyreDescription') : prerequisiteText"
          :model-value="eventRules.isMandatoryPitstopTyreChangeRequired"
          :disabled="!hasStops && !eventRules.isMandatoryPitstopTyreChangeRequired"
          @update:model-value="eventRules.isMandatoryPitstopTyreChangeRequired = Boolean($event)"
        />
        <ConfigToggle
          :label="t('form.isMandatoryPitstopSwapDriverRequired')"
          :description="swapDescription"
          :model-value="eventRules.isMandatoryPitstopSwapDriverRequired"
          :disabled="!canSwap && !eventRules.isMandatoryPitstopSwapDriverRequired"
          @update:model-value="eventRules.isMandatoryPitstopSwapDriverRequired = Boolean($event)"
        />
      </div>
    </ConfigSection>
    <p class="config-caption">{{ t('eventRulesPage.unitNote') }}</p>
    <p class="config-caption">{{tr('正常驶入维修区即可重置单次驾驶计时，无需停车。执行处罚时例外。','Normal pit entry resets the stint timer without a stop. Serving penalties is an exception.')}}</p>
  </div>
</template>

<script setup lang="ts">
import ConfigSection from './ConfigSection.vue'
import ConfigToggle from './ConfigToggle.vue'
import { computed } from 'vue'
import { checkRaceRules, raceTime } from '../utils/raceRules'
import type { AllConfigs } from '../types/configuration'
import { t,tr } from '../i18n'
import { Win11Input, Win11Select } from './win11'

const props = defineProps<{ configs: AllConfigs }>()
const eventRules = computed(() => props.configs.eventRules)
const check = computed(() => checkRaceRules(props.configs))
const crew=computed(()=>{
  const counts=new Map<number,number>()
  for(const e of props.configs.entryList.entries)counts.set(e.drivers.length,(counts.get(e.drivers.length)||0)+1)
  return Array.from(counts,([n,count])=>tr(n+' 人车队 × '+count,n+'-driver '+(count === 1 ? 'team' : 'teams')+' × '+count))
})
const generalErrors = computed(() => check.value.errors.filter(message => !Object.values(check.value.fields).includes(message)))
const qualifyingOptions = computed(() => [
  { value: 1, label: t('eventRulesPage.fastestLap') },
  { value: 2, label: t('eventRulesPage.averageLap') }
])
const hasStops = computed(() => eventRules.value.mandatoryPitstopCount > 0)
const canRefuel = computed(() => hasStops.value && eventRules.value.isRefuellingAllowedInRace)
const canSwap = computed(() => hasStops.value && eventRules.value.maxDriversCount > 1)
const pitWindowMinutes = computed(() => minutes(eventRules.value.pitWindowLengthSec))
const stintMinutes = computed(() => minutes(eventRules.value.driverStintTimeSec))
const totalMinutes = computed(() => minutes(eventRules.value.maxTotalDrivingTime))
const stopsHint = computed(() => t(hasStops.value ? 'eventRulesPage.mandatoryStopsEnabled' : 'eventRulesPage.mandatoryStopsDisabled'))
const pitWindowHint = computed(() => eventRules.value.mandatoryPitstopCount !== 1 ? t('eventRulesPage.windowNeedsOne') : t('eventRulesPage.centeredWindow'))
const refuelDescription = computed(() => {
  if (!hasStops.value) return prerequisiteText.value
  return t(canRefuel.value ? 'eventRulesPage.mandatoryRefuellingDescription' : 'eventRulesPage.requiresRefuelling')
})
const prerequisiteText = computed(() => t('eventRulesPage.requiresMandatoryStop'))
const swapDescription = computed(() => !hasStops.value ? prerequisiteText.value : eventRules.value.maxDriversCount <= 1 ? t('eventRulesPage.requiresMultipleDrivers') : t('eventRulesPage.mandatoryDriverSwapDescription'))
function clearLimits() {
  eventRules.value.driverStintTimeSec = -1
  eventRules.value.maxTotalDrivingTime = -1
}
function integer(value: string, fallback: number) {
  return value === '' ? fallback : Number(value)
}
function minutes(seconds: number) { return seconds > 0 ? Number((seconds / 60).toFixed(4)) : '' }
function toSeconds(value: string) { return Math.round(Number(value) * 60) || -1 }
function durationHint(seconds: number) {
  return seconds > 0 ? raceTime(seconds) : t('eventRulesPage.offHint')
}
function setPitWindow(value: string) { eventRules.value.pitWindowLengthSec = toSeconds(value) }
function setStops(value: string) {
  if (value === '') return
  eventRules.value.mandatoryPitstopCount = Number(value)
  if (Number(value) !== 1) eventRules.value.pitWindowLengthSec = -1
  if (!hasStops.value) {
    eventRules.value.isMandatoryPitstopRefuellingRequired = false
    eventRules.value.isMandatoryPitstopTyreChangeRequired = false
    eventRules.value.isMandatoryPitstopSwapDriverRequired = false
  }
}
function setDrivers(value: string) {
  eventRules.value.maxDriversCount = integer(value, eventRules.value.maxDriversCount)
  if (eventRules.value.maxDriversCount === 1) eventRules.value.isMandatoryPitstopSwapDriverRequired = false
}
function setRefuelling(value: boolean) {
  eventRules.value.isRefuellingAllowedInRace = value
  if (!value) {
    eventRules.value.isRefuellingTimeFixed = false
    eventRules.value.isMandatoryPitstopRefuellingRequired = false
  }
}
</script>

<style scoped>
.pit-window { display: flex; align-items: center; gap: 10px; }
.clear-limits, .pit-window button { color: var(--config-accent); white-space: nowrap; font-size: var(--type-caption); }
.race-check { display: grid; gap: 8px; margin-top: 16px; font-size: var(--type-body); }
.race-check:empty { display: none; }
.race-plan {
  display: flex; flex-wrap: wrap; gap: 8px 24px;
  padding: 12px 14px; border-radius: 8px;
  background: var(--win11-control-bg);
  color: var(--win11-text-secondary); font-size: var(--type-caption);
}
.race-plan strong { color: var(--config-accent); }
.race-plan b { color: var(--win11-text); margin-left: 4px; font-variant-numeric: tabular-nums; }
.rule-error, .rule-warning { padding: 9px 12px; border-radius: 6px; line-height: 1.5; }
.rule-error { color: rgb(var(--win11-error-text-rgb)); background: rgb(var(--win11-error-text-rgb) / .08); }
.rule-warning { background: rgb(var(--win11-warning-text-rgb) / .12); }
</style>
