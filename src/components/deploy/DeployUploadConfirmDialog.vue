<script setup lang="ts">
import { computed } from 'vue'
import { t, tr, currentLanguage } from '../../i18n'
import { raceTime } from '../../utils/raceRules'
import { isPublic } from '../../utils/configCheck'
import { formatTrackName } from '../../types/defaults'
import { Win11Dialog, Win11Button } from '../win11'
import type { AllConfigs } from '../../types/configuration'
import type { Profile } from './agentDisplay'

const props = defineProps<{
  modelValue: boolean
  title: string
  hint: string
  server: Profile
  staging: boolean
  confirmText: string
  warnings: string[]
  configs: AllConfigs
  loading?: boolean
}>()
const emit = defineEmits<{ 'update:modelValue': [value: boolean]; confirm: []; cancel: [] }>()
function cancel() {
  emit('cancel')
  emit('update:modelValue', false)
}
const race = computed(() => props.configs.event)
const rules = computed(() => props.configs.eventRules)
const publicServer = computed(() => isPublic(props.configs))
const duration = (s: number) => (s === -1 ? t('eventRulesPage.unlimitedHint') : raceTime(s))
const yes = (v: boolean) => t(v ? 'deploy.confirmYes' : 'deploy.confirmNo')
const warnings = computed(() => [...new Set(props.warnings)])
const ruleRows = computed(() => {
  const r = rules.value
  return [
    [t('deploy.confirmMandatoryPitstopCount'), r.mandatoryPitstopCount],
    [t('deploy.confirmPitWindowLengthSec'), duration(r.pitWindowLengthSec)],
    [t('deploy.confirmDriverStintTimeSec'), duration(r.driverStintTimeSec)],
    [tr('每人总驾驶上限', 'Total per driver'), duration(r.maxTotalDrivingTime)],
    [t('eventRulesPage.maxDrivers'), r.maxDriversCount],
    [t('deploy.confirmTyreSetCount'), r.tyreSetCount],
    [t('deploy.confirmRefuellingAllowedInRace'), yes(r.isRefuellingAllowedInRace)],
    [t('deploy.confirmRefuellingTimeFixed'), yes(r.isRefuellingTimeFixed)],
    [t('deploy.confirmMandatoryPitstopRefuellingRequired'), yes(r.isMandatoryPitstopRefuellingRequired)],
    [t('deploy.confirmMandatoryPitstopTyreChangeRequired'), yes(r.isMandatoryPitstopTyreChangeRequired)],
    [t('deploy.confirmMandatoryPitstopSwapDriverRequired'), yes(r.isMandatoryPitstopSwapDriverRequired)],
  ]
})
</script>

<template>
  <Win11Dialog
    :model-value="modelValue"
    :title="title"
    width="716px"
    :z-index="2100"
    :close-on-click-modal="false"
    @close="cancel"
  >
    <div class="review">
      <div class="target">
        <svg
          width="22"
          height="22"
          viewBox="0 0 24 24"
          stroke="currentColor"
          stroke-width="1.6"
          fill="none"
          aria-hidden="true"
        >
          <rect x="3" y="3" width="18" height="7" rx="2" />
          <rect x="3" y="14" width="18" height="7" rx="2" />
          <path d="M6 6.5h3M6 17.5h3" />
        </svg>
        <div>
          <strong>{{ server.name }}</strong> <span>{{ server.host }}:{{ server.port }}</span>
        </div>
        <b>{{
          staging ? tr('下次启动生效', 'On next start') : tr('替换当前配置', 'Replace current settings')
        }}</b>
      </div>
      <p class="hint">{{ hint }}</p>

      <div class="summary">
        <div>
          <small>{{ t('deploy.confirmServerName') }}</small
          ><strong>{{ configs.settings.serverName || '—' }}</strong>
        </div>
        <div>
          <small>{{ t('deploy.confirmTrack') }}</small
          ><strong>{{ formatTrackName(race.track, currentLanguage) }}</strong>
        </div>
        <div>
          <small>{{ t('deploy.confirmCarGroup') }}</small
          ><strong>{{ configs.settings.carGroup }}</strong>
        </div>
        <div>
          <small>{{ t('deploy.confirmMaxSlots') }}</small
          ><strong>{{ configs.settings.maxCarSlots }}</strong>
        </div>
      </div>

      <details v-if="warnings.length" open class="warnings">
        <summary>{{ tr('部署前请核对', 'Review before deploying') }} · {{ warnings.length }}</summary>
        <ul>
          <li v-for="warning in warnings" :key="warning">{{ warning }}</li>
        </ul>
      </details>
      <section>
        <div class="heading">
          <h4>{{ t('deploy.confirmSectionSessions') }}</h4>
          <span>{{ raceTime(race.sessions.reduce((n, s) => n + s.sessionDurationMinutes * 60, 0)) }}</span>
        </div>
        <div class="sessions">
          <div class="session" v-for="(s, i) in race.sessions" :key="i">
            <span>{{ String(i + 1).padStart(2, '0') }}</span>
            <strong>{{
              t('sessionTypes.' + { P: 'practice', Q: 'qualify', R: 'race' }[s.sessionType])
            }}</strong>
            <span
              >{{ t('daysOfWeekend.' + ['', 'friday', 'saturday', 'sunday'][s.dayOfWeekend]) }} ·
              {{ String(s.hourOfDay).padStart(2, '0') }}:00</span
            >
            <span>{{ raceTime(s.sessionDurationMinutes * 60) }}</span>
            <span>×{{ s.timeMultiplier }}</span>
          </div>
        </div>
      </section>
      <section>
        <div class="heading">
          <h4>{{ t('deploy.confirmSectionWeather') }}</h4>
          <span>{{
            race.weatherRandomness
              ? tr('动态天气 · 基准值', 'Dynamic · baseline')
              : tr('固定天气', 'Static weather')
          }}</span>
        </div>
        <div class="weather">
          <span
            >{{ t('deploy.confirmAmbientTemp') }} <b>{{ race.ambientTemp }} °C</b></span
          >
          <span
            >{{ t('deploy.confirmCloudLevel') }} <b>{{ Math.round(race.cloudLevel * 100) }}%</b></span
          >
          <span
            >{{ t('deploy.confirmRain') }} <b>{{ Math.round(race.rain * 100) }}%</b></span
          >
          <span
            >{{ t('deploy.confirmWeatherRandomness') }} <b>{{ race.weatherRandomness }}</b></span
          >
        </div>
      </section>
      <details class="rules">
        <summary>
          {{ t('deploy.confirmSectionRules') }}
          <span>{{
            publicServer ? tr('公开服使用默认规则', 'Public server defaults') : tr('私服', 'Private server')
          }}</span>
        </summary>
        <dl>
          <div v-for="[key, value] in ruleRows" :key="key">
            <dt>{{ key }}</dt>
            <dd>{{ value }}</dd>
          </div>
        </dl>
      </details>
    </div>
    <template #footer>
      <Win11Button variant="secondary" @click="cancel">{{ t('common.cancel') }}</Win11Button>
      <Win11Button :loading="loading" @click="emit('confirm')">{{ confirmText }}</Win11Button>
    </template>
  </Win11Dialog>
</template>

<style scoped>
.review {
  display: grid;
  gap: 16px;
  line-height: 1.5;
  overflow-wrap: anywhere;
  font-variant-numeric: tabular-nums;
  container-type: inline-size;
}
.target,
.heading,
.weather,
dl div {
  display: flex;
  align-items: center;
  gap: 10px;
}
.target svg,
.target b {
  color: var(--win11-accent);
  flex: none;
}
.target strong {
  font-size: 16px;
  margin-right: 6px;
}
.target b {
  margin-left: auto;
  font-size: 12px;
  background: rgb(var(--win11-accent-rgb) / 0.09);
  border-radius: 6px;
  padding: 4px 9px;
}
.hint,
.target span,
.heading span,
.summary small,
.weather,
.rules span,
.session span:first-child,
dt {
  color: var(--win11-text-secondary);
  font-size: 13px;
}
.hint {
  margin-top: -10px;
}
.summary {
  display: grid;
  grid-template-columns: 1.55fr 1.4fr 1fr 0.85fr;
  background: var(--win11-control-bg);
  border-radius: 9px;
  padding: 13px 0;
  row-gap: 12px;
}
.summary div {
  padding: 0 14px;
}
.summary div + div {
  border-left: 1px solid var(--win11-border);
}
.summary strong {
  display: block;
  margin-top: 3px;
  font-size: 15px;
}
summary {
  cursor: pointer;
  user-select: none;
}
summary,
h4,
strong,
b,
dd {
  font-weight: 600;
}
.warnings {
  padding: 10px 14px;
  border-radius: 8px;
  background: rgb(var(--win11-warning-text-rgb) / 0.075);
  border: 1px solid rgb(var(--win11-warning-text-rgb) / 0.28);
}
.warnings summary::marker,
.warnings li::marker {
  color: rgb(var(--win11-warning-text-rgb));
}
ul {
  list-style: disc;
  padding-left: 18px;
  margin-top: 5px;
  font-size: 13px;
}
li + li {
  margin-top: 3px;
}
.heading,
dl div {
  justify-content: space-between;
}
.heading {
  margin-bottom: 8px;
}
.sessions {
  border-radius: 8px;
  border: 1px solid var(--win11-border);
}
.session {
  display: grid;
  grid-template-columns: 25px 1.3fr 1.45fr 1fr 36px;
  align-items: center;
  gap: 8px;
  padding: 9px 13px;
  font-size: 13px;
}
.session span:last-child {
  text-align: right;
  color: var(--win11-text-secondary);
}
.session + .session,
.rules {
  border-top: 1px solid var(--win11-border);
}
.weather {
  flex-wrap: wrap;
  justify-content: space-between;
}
.weather b {
  color: var(--win11-text);
  margin-left: 4px;
}
.rules {
  padding-top: 12px;
}
.rules span {
  float: right;
  font-weight: 400;
}
dl {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 9px 24px;
  margin-top: 12px;
}
dd {
  text-align: right;
  flex: none;
}
@container (max-width:525px) {
  .summary {
    grid-template-columns: 1fr 1fr;
  }
  .summary div:nth-child(3) {
    border: 0;
  }
  .session {
    grid-template-columns: 22px 1fr auto;
  }
  .session span:nth-child(4) {
    grid-column: 2;
  }
  .session span:last-child {
    text-align: left;
  }
  dl {
    grid-template-columns: 1fr;
  }
}
</style>
