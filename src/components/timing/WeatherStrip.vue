<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { tr } from '../deploy/agentDisplay'
import { dash, type Timing, type Weather, type Split } from './model'
import TrendLine from './TrendLine.vue'

const props = defineProps<{ live?: Timing; stale: boolean; now: number; history: Weather[] }>()
const open = ref(false),
  minutes = ref(30)
const cfg = computed(() => props.live?.config)
const sample = computed(() => props.live?.capabilities.weather ? props.live.weather : null)
const stale = computed(() => props.stale || (!!sample.value && props.now - sample.value.at >= 5000))
const weather = computed(() => stale.value ? null : sample.value)
const status = computed(() => {
  if (props.stale) return tr('连接中断', 'Disconnected')
  if (stale.value) return tr('天气已过期', 'Weather expired')
  const port = cfg.value?.diagnosticsPort
  const udp = port ? 'UDP ' + port : 'UDP'
  switch (props.live?.source.weatherState) {
    case 'live': return udp + tr(' · 实时', ' · Live')
    case 'disabled': return tr('未设置天气端口', 'Weather port disabled')
    case 'stopped': return tr('专服已停止', 'Server stopped')
    case 'waiting': return tr('等待 ', 'Waiting for ') + udp
    case 'bind': return udp + tr(' 绑定失败，请关闭天气工具并检查端口', ' bind failed. Close weather probe and check port.')
    case 'format': return tr('天气包格式不支持', 'Unsupported weather packet')
    case 'error': return tr('天气接收失败，正在重试', 'Weather unavailable. Retrying.')
    case 'stale': return tr('天气已过期', 'Weather expired')
    default: return weather.value ? tr('实时', 'Live') : tr('专服日志暂无实况', 'No live weather in logs')
  }
})
const percent = (n?: Split) => (n == null ? dash : Math.round(n * 100) + '%')
const temp = (n?: Split) => (n == null ? dash : Number(n.toFixed(1)) + '°C')
const values = computed(() => [
  [tr('气温', 'Air'), temp(weather.value?.ambient)],
  [tr('路温', 'Track'), temp(weather.value?.road)],
  [tr('云量', 'Cloud'), percent(weather.value?.cloud)],
  [tr('降雨', 'Rain'), percent(weather.value?.rain)],
  [tr('路面湿度', 'Wetness'), percent(weather.value?.wetness)]
])
const samples = computed(() => props.history.filter((v) => props.now - v.at <= minutes.value * 60000))
const line = (key: keyof Weather, scale = 1) => samples.value.map((s) => (s[key] == null ? null : s[key] * scale))
const deltas = computed(() => {
  const prev = samples.value.find((s) => s.at > props.now - 5 * 60000)
  const w = weather.value
  return (['ambient', 'road', 'cloud', 'rain', 'wetness'] as const).map((k, i) => {
    if (!w || !prev || w[k] == null || prev[k] == null || stale.value) return ''
    const d = Math.round((w[k] - prev[k]) * (i < 2 ? 1 : 100))
    return d ? (d > 0 ? '↑' : '↓') + Math.abs(d) + (i < 2 ? '°C' : 'pp') : ''
  })
})
const summary = computed(() =>
  [
    tr('基础气温', 'Air') + ' ' + temp(cfg.value?.ambient),
    tr('云量', 'Cloud') + ' ' + percent(cfg.value?.cloud),
    tr('降雨', 'Rain') + ' ' + percent(cfg.value?.rain),
    tr('随机性', 'Randomness') + ' ' + (cfg.value?.randomness ?? dash)
  ].join('   ·   ')
)
watch(
  () => props.live?.epoch,
  () => {
    open.value = false
  }
)
</script>
<template>
  <section class="slab weather">
    <button class="readings" :aria-expanded="open" @click="open = !open">
      <div class="condition">
        <svg viewBox="0 0 28 24" width="28" height="24" fill="none" stroke="currentColor" stroke-width="1.5">
          <path d="M7 19a5 5 0 0 1-1-10 7.5 7.5 0 0 1 14.7 1A4.5 4.5 0 1 1 21 19Z" />
          <path v-if="weather?.rain" d="M10 21l-1 2m6-2-1 2m6-2-1 2" />
        </svg>
        <div>
          <strong>{{ tr('天气与路况', 'Weather & track') }}</strong>
          <small>{{
            status
          }}</small>
        </div>
      </div>
      <div v-for="([name, value], i) in values" :key="name" class="reading">
        <span>{{ name }}</span> <b>{{ value }}</b> <small>{{ deltas[i] }}</small>
      </div>
      <span>{{ open ? '⌃' : '⌄' }}</span>
    </button>
    <div v-if="cfg && (open || !weather)" class="baseline">
      <b>{{ tr('服务器天气配置', 'Server settings') }}</b> {{ summary }}
      <span v-if="open">{{
        tr('仅代表赛事预设，实际天气随模拟变化。', 'Configured values only. Actual conditions may vary.')
      }}</span>
    </div>
    <div v-if="open && weather" class="charts">
      <select v-model="minutes" :aria-label="tr('时间范围', 'Period')">
        <option v-for="m in [15, 30, 60]" :key="m" :value="m">{{ m }} min</option>
      </select>
      <TrendLine :series="[line('ambient'), line('road')]" :labels="[values[0][0], values[1][0]]" unit="°C" />
      <TrendLine
        :series="[line('rain', 100), line('cloud', 100)]"
        :labels="[values[3][0], values[2][0]]"
        unit="%"
      />
    </div>
  </section>
</template>
<style scoped>
.weather {
  overflow: hidden;
}
.weather .readings {
  display: flex;
  width: 100%;
  gap: 12px;
  align-items: center;
  justify-content: space-between;
  padding: 10px 16px;
  text-align: left;
  background: transparent;
  height: auto;
  flex-wrap: wrap;
}
.condition {
  display: flex;
  align-items: center;
  gap: 10px;
}
.condition small {
  display: block;
}
.reading span,
.baseline {
  font-size: 12px;
  color: var(--win11-text-secondary);
}
.reading b {
  font-size: 16px;
  margin-left: 6px;
}
.baseline {
  padding: 6px 16px;
  border-top: 1px solid var(--win11-border);
  display: flex;
  gap: 15px;
  flex-wrap: wrap;
}
.baseline b {
  font-weight: 500;
  color: var(--win11-text);
}
.charts {
  display: grid;
  grid-template-columns: auto 1fr 1fr;
  align-items: start;
  gap: 15px;
  padding: 12px 16px;
}
</style>
