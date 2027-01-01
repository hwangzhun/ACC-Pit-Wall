<template>
  <div class="event-form config-stack">
    <ConfigSection icon="cloud" :title="t('form.trackAndWeather')">
      <template #aside><span class="config-status">{{ weatherLabel }} · {{ event.ambientTemp }} °C</span></template>
      <div class="config-fields">
        <div class="config-field">
          <label>{{ t('form.track') }}</label>
          <Win11Select v-model="event.track" :options="trackOptions" />
        </div>
        <div class="config-field">
          <label for="ambientTemp">{{ t('form.ambientTemp') }}</label>
          <Win11Input v-model.number="event.ambientTemp" id="ambientTemp" type="number" />
        </div>
      </div>
      <div class="config-fields three weather-controls">
        <Win11Slider v-model="event.cloudLevel" :label="t('form.cloudLevel')" :max="1" :step="0.1" />
        <Win11Slider v-model="event.rain" :label="t('form.rain')" :max="1" :step="0.1" />
        <Win11Slider v-model="event.weatherRandomness" :disabled="!!event.isFixedConditionQualification" :label="t('form.weatherRandomness')" :max="7" />
      </div>
      <div class="config-switches">
        <ConfigToggle
          :model-value="event.isFixedConditionQualification" @update:model-value="setFixed"
          :label="t('form.isFixedConditionQualification')"
          :description="t('eventPage.fixedQualificationDescription')"
        />
        <ConfigToggle
          v-model="event.simracerWeatherConditions"
          :label="t('form.simracerWeatherConditions')"
          :description="t('eventPage.simracerDescription')"
        />
      </div>
    </ConfigSection>

    <ConfigSection icon="clock" :title="t('form.timeSettings')">
      <div class="config-fields four">
        <div class="config-field">
          <label for="preRaceWaitingTimeSeconds">{{ t('form.preRaceWaitingTimeSeconds') }}</label>
          <Win11Input v-model.number="event.preRaceWaitingTimeSeconds" id="preRaceWaitingTimeSeconds" :min="30" type="number" />
        </div>
        <div class="config-field">
          <label for="postQualySeconds">{{ t('form.postQualySeconds') }}</label>
          <Win11Input v-model.number="event.postQualySeconds" id="postQualySeconds" :min="0" type="number" />
        </div>
        <div class="config-field">
          <label for="postRaceSeconds">{{ t('form.postRaceSeconds') }}</label>
          <Win11Input v-model.number="event.postRaceSeconds" id="postRaceSeconds" :min="0" type="number" />
        </div>
        <div class="config-field">
          <label for="sessionOverTimeSeconds">{{ t('form.sessionOverTimeSeconds') }}</label>
          <Win11Input v-model.number="event.sessionOverTimeSeconds" id="sessionOverTimeSeconds" type="number" strict-number :min="0" :error="Number.isInteger(event.sessionOverTimeSeconds) && event.sessionOverTimeSeconds >= 0 ? '' : t('eventRulesPage.overtimeError')" />
        </div>
      </div>
      <div class="config-actions mt-3">
        <label for="lapHint" class="config-caption">{{tr('预计单圈（秒，可选）','Expected lap (s, optional)')}}</label>
        <div style="width:96px"><Win11Input id="lapHint" type="number" v-model.number="lap" /></div>
        <button v-if="lap && lap>0" class="underline" @click="event.sessionOverTimeSeconds=Math.ceil(lap*107/100)">{{tr('采用建议延长时间','Apply suggested overtime')}} · {{ Math.ceil(lap*107/100) }} s</button>
        <span class="config-caption" v-else>{{tr('建议延长时间为圈速的 107%','Suggested overtime is 107% of lap time')}}</span>
      </div>
    </ConfigSection>

    <ConfigSection icon="flag"  :title="t('form.sessions')">
      <template #aside>
        <div class="config-actions">
          <span class="config-caption">{{ sessionSummary }}</span>
          <Win11Button @click="addSession">+ {{ t('eventPage.addSession') }}</Win11Button>
        </div>
      </template>
      <div v-for="(session, index) in event.sessions" :key="index" class="session-row">
        <span class="session-index">{{ String(index + 1).padStart(2, '0') }}</span>
        <div class="config-fields session-fields">
          <div class="config-field">
            <label>{{ t('form.sessionType') }}</label>
            <Win11Select v-model="session.sessionType" :options="sessionTypeOptions" />
          </div>
          <div class="config-field">
            <label>{{ t('form.dayOfWeekend') }}</label>
            <Win11Select v-model="session.dayOfWeekend" :options="dayOfWeekendOptions" />
          </div>
          <div class="config-field">
            <label>{{ t('form.timeOfDay') }}</label>
            <Win11Select v-model="session.hourOfDay" :options="hourOptions" />
          </div>
          <div class="config-field">
            <label :for="'duration-' + index">{{ t('form.sessionDurationMinutes') }}</label>
            <Win11Input v-model.number="session.sessionDurationMinutes" :id="'duration-' + index" type="number" strict-number :min="1" :error="Number.isInteger(session.sessionDurationMinutes) && session.sessionDurationMinutes > 0 ? '' : t('eventRulesPage.durationError')" />
          </div>
          <div class="config-field">
            <label :for="'multiplier-' + index">{{ t('form.timeMultiplier') }}</label>
            <Win11Input v-model.number="session.timeMultiplier" :id="'multiplier-' + index" :min="0" :max="24" type="number" />
          </div>
        </div>
        <button class="win11-button-icon" :title="t('common.delete')" @click="removeSession(index)">
          <svg class="w-5 h-5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="1.7" d="M4 6h16M9 6V3h6v3M6 6l1 15h10l1-15M10 10v7m4-7v7" />
          </svg>
        </button>
      </div>
      <p v-if="!event.sessions.some(s => s.sessionType === 'P' || s.sessionType === 'Q')"
        :class="event.sessions.length ? 'win11-error' : 'config-caption'">{{ t('eventRulesPage.needPractice') }}</p>
      <details class="mt-4">
        <summary class="cursor-pointer">{{tr('成绩文件附加信息（可选）','Optional result metadata')}}</summary>
        <Win11Input class="mt-3" v-model="event.metaData" placeholder="metaData" />
      </details>
    </ConfigSection>
  </div>
</template>

<script lang="ts">
const weatherHistory=new WeakMap<import('../types/configuration').Event,number>()
</script>
<script setup lang="ts">
import ConfigSection from './ConfigSection.vue'
import ConfigToggle from './ConfigToggle.vue'
import { computed } from 'vue'
import type { Event as EventType } from '../types/configuration'
import { getTrackOptions } from '../i18n/mappings'
import { t, tr } from '../i18n'
import { ref,watch } from 'vue'
import { Win11Input, Win11Select, Win11Slider, Win11Button } from './win11'

const props = defineProps<{
  event: EventType
}>()


const lap=ref<number>()
watch(()=>props.event.track,()=>{lap.value=undefined})
function setFixed(on:number){
  const e=props.event
  if(on) {weatherHistory.set(e,e.weatherRandomness);e.weatherRandomness=0}
  else e.weatherRandomness=weatherHistory.get(e)??e.weatherRandomness
  e.isFixedConditionQualification=on
}
const trackOptions = computed(() => getTrackOptions())
const totalSessionMinutes = computed(() => props.event.sessions.reduce((sum, session) => sum + Math.max(0, Number(session.sessionDurationMinutes) || 0), 0))
const sessionSummary = computed(() => props.event.sessions.length
  ? t('eventPage.sessionSummary').replace('{count}', String(props.event.sessions.length)).replace('{minutes}', String(totalSessionMinutes.value)).replace(/^1 sessions/,'1 session').replace(' 1 total minutes',' 1 minute')
  : t('eventPage.sessionsSubtitle'))
const weatherLabel = computed(() => {
  if (props.event.weatherRandomness) return tr('动态天气 · 基准','Dynamic · baseline')
  if (props.event.rain >= 0.7) return t('weather.heavyRain')
  if (props.event.rain >= 0.35) return t('weather.mediumRain')
  if (props.event.rain > 0) return t('weather.lightRain')
  if (props.event.cloudLevel >= 0.75) return t('weather.heavyCloud')
  if (props.event.cloudLevel >= 0.4) return t('weather.mediumCloud')
  if (props.event.cloudLevel > 0.1) return t('weather.lightCloud')
  return t('weather.clear')
})

const sessionTypeOptions = computed(() => [
  { label: t('sessionTypes.practice'), value: 'P' },
  { label: t('sessionTypes.qualify'), value: 'Q' },
  { label: t('sessionTypes.race'), value: 'R' }
])

const dayOfWeekendOptions = computed(() => [
  { label: t('daysOfWeekend.friday'), value: 1 },
  { label: t('daysOfWeekend.saturday'), value: 2 },
  { label: t('daysOfWeekend.sunday'), value: 3 }
])

const hourOptions = computed(() =>
  Array.from({ length: 24 }, (_, i) => ({
    label: `${String(i).padStart(2, '0')}:00`,
    value: i
  }))
)

function addSession() {
  props.event.sessions.push({
    dayOfWeekend: 2,
    hourOfDay: 14,
    sessionDurationMinutes: 60,
    sessionType: 'P',
    timeMultiplier: 1
  })
}

function removeSession(index: number) {
  props.event.sessions.splice(index, 1)
}
</script>

<style scoped>
.weather-controls { column-gap: 32px; }
.session-row {
  display: grid;
  grid-template-columns: auto 1fr auto;
  gap: 14px;
  align-items: end;
  border-top: 1px solid var(--win11-border);
  padding: 14px 0;
}
.session-index {
  color: var(--config-accent);
  font: 600 14px/40px monospace;
}
.session-fields {
  grid-template-columns: repeat(5, minmax(0, 1fr));
  align-items: end;
}
.win11-button-icon:hover { color: rgb(var(--win11-error-text-rgb)); }
@container (max-width: 870px) {
  .session-fields { grid-template-columns: repeat(2, minmax(0, 1fr)); }
  .session-row { align-items: start; }
}
@container (max-width: 520px) {
  .session-fields { grid-template-columns: minmax(0, 1fr); }
}
</style>
