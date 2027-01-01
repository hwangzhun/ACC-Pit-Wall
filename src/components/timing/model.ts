import { computed, ref, shallowRef, watch } from 'vue'
import { tr } from '../deploy/agentDisplay'

export type Split = number | null
export interface Lap {
  time: Split
  number: number
  valid: boolean | null
  splits: Split[]
  driver?: number
}
export interface Car {
  id: number
  number: Split
  model: Split
  online?: boolean | null
  pos?: Split
  team?: string
  name?: string
  roster?: boolean
  cup?: Split
  laps: Split
  last: Split
  lastSplit?: Split
  currentSplits?: Split[]
  unflaggedBest?: Split
  best: Split
  splits: Split[]
  bestSplits: Split[]
  history: Lap[]
  drivers?: string[]
  driverTimes?: Split[]
  missingPit?: Split
  total?: Split
}
export interface Penalty {
  id: number
  type: string
  reason: string
  value: Split
  lap: Split
  cleared: Split
  driver: Split
}
export interface Standings {
  track: string
  kind: string
  index: Split
  wet: boolean | null
  cars: Car[]
  penalties: Penalty[]
}
export interface Weather {
  ambient: Split
  road: Split
  rain: Split
  cloud: Split
  wetness: Split
  at: number
}
export interface Timing {
  epoch: number
  config: {
    name: string
    track: string
    maxCars: Split
    dump: Split
    directory: boolean
    sessions: { kind: string; minutes: Split; multiplier: Split }[]
    ambient: Split
    rain: Split
    cloud: Split
    diagnosticsPort?: Split
    randomness: Split
  }
  session: { kind: string; phase: string; track: string; estimated?: boolean; started: Split; ended: Split; online: Split }
  capabilities: { log: boolean; weather: boolean; position: boolean; laps: boolean }
  weather: Weather | null
  cars: Car[]
  events: { at: number; code: string; id: Split; time: Split }[]
  result: string | null
  source: {
    at: Split
    sent: number
    partial: boolean
    state: 'live' | 'waiting' | 'unavailable' | 'stale'
    console?: boolean
    weatherState?: string
    nativeDelayMs?: Split
    joinLog?: string | null
    lapLog?: string | null
    splitLog?: string | null
  }
}
export interface Feed {
  id: string
  received: number
  serverTime: number
  service: string
  results: string[]
  live?: Timing
  version: string
}
export const feed = shallowRef<Feed>()
export const controls = shallowRef<{
  servers: { value: string; label: string }[]
  selected: string
  busy: boolean
  online: boolean
  select: (id: string) => void
  result: (name: string) => Promise<Standings>
  download: (name: string) => Promise<string | null>
}>()
export const wall = ref(false)
export const clock = ref(Date.now())
export const connected = computed(
  () => !!controls.value?.online && !!feed.value && clock.value - feed.value.received < 15000
)
export const isLive = computed(
  () =>
    connected.value &&
    feed.value?.service === 'running' &&
    feed.value.live?.source.state === 'live' &&
    !['over', 'waiting'].includes(feed.value.live.session.phase)
)
export const dash = '—'
export function time(ms?: Split) {
  if (!ms || ms < 0 || ms >= 2147483647) return dash
  ms = Math.round(ms)
  const seconds = (Math.floor(ms / 1000) % 60).toString().padStart(2, '0')
  return (ms >= 60000 ? Math.floor(ms / 60000) + ':' : '') + seconds + '.' + String(ms % 1000).padStart(3, '0')
}
export function duration(ms?: Split) {
  if (ms == null || !Number.isFinite(ms) || ms < 0) return dash
  return [Math.floor(ms / 3600000), Math.floor(ms / 60000) % 60, Math.floor(ms / 1000) % 60]
    .map((v) => String(v).padStart(2, '0'))
    .join(':')
}
export const cup = (n?: Split) => (n == null ? dash : (['PRO', 'PRO-AM', 'AM', 'SILVER', 'NAT'][n] ?? 'Cup ' + n))
export const carNo = (c?: Car) => (c ? (c.number == null ? 'ID ' + c.id : '#' + c.number) : dash)
export const average = (laps: Lap[]) => {
  const times = laps
    .filter((l) => l.valid === true && l.time && l.time > 0)
    .slice(-5)
    .map((l) => l.time!)
  return times.length === 5 ? time(times.reduce((a, b) => a + b, 0) / 5) : dash
}
export function order(cars: Car[], official: boolean) {
  return [...cars].sort(
    (a, b) =>
      (official ? (a.pos ?? Infinity) - (b.pos ?? Infinity) : 0) ||
      (a.number ?? Infinity) - (b.number ?? Infinity) ||
      a.id - b.id
  )
}
const names: Record<string, [string, string]> = {
  rainStart: ['开始降雨', 'Rain started'],
  rainEnd: ['降雨停止', 'Rain stopped'],
  outage: ['赛事数据中断', 'Timing interrupted'],
  resumed: ['赛事数据恢复', 'Timing restored'],
  P: ['练习赛', 'Practice'],
  Q: ['排位赛', 'Qualifying'],
  R: ['正赛', 'Race'],
  waiting: ['等待车手', 'Waiting for drivers'],
  pre: ['准备开始', 'Pre-session'],
  formation: ['暖胎圈', 'Formation lap'],
  active: ['比赛中', 'Session active'],
  overtime: ['赛段延时', 'Overtime'],
  over: ['赛段结束', 'Session over'],
  changed: ['切换赛段', 'Session changed'],
  join: ['加入服务器', 'Joined'],
  leave: ['断开连接', 'Disconnected'],
  swap: ['更换车手', 'Driver swap'],
  lap: ['完成一圈', 'Lap completed'],
  invalid: ['无效圈', 'Invalid lap'],
  fastest: ['刷新全场最快圈', 'Session best'],
  personal: ['刷新本车最佳圈', 'Car best']
}
export const label = (key?: string) => (key && names[key] ? tr(...names[key]) : dash)

// Collect only measured readings. Keep the buffer across tab switches.
export const weatherHistory = shallowRef<Weather[]>([])
watch(feed, (next, old) => {
  if (next?.id !== old?.id || next?.live?.epoch !== old?.live?.epoch) weatherHistory.value = []
  const sample = next?.live?.weather
  if (!next?.live?.capabilities.weather || !sample || !Number.isFinite(sample.at)) return
  const previous = weatherHistory.value[weatherHistory.value.length - 1]
  if (previous && sample.at - previous.at < 10000) return
  weatherHistory.value = [...weatherHistory.value.filter((s) => sample.at - s.at <= 3600000), sample].slice(-361)
})

// Desktop events share the same server clock as the Agent. Never interpolate across outages.
export const localEvents = shallowRef<Timing['events']>([])
function note(code: string, at: number) {
  localEvents.value = [{ at, code, id: null, time: null }, ...localEvents.value].slice(0, 100)
}
watch(connected, (ready, wasReady) => {
  const f = feed.value
  if (!f?.live || !f.serverTime) return
  if (!ready && wasReady) note('outage', f.serverTime + Math.max(0, clock.value - f.received))
  else if (ready && localEvents.value[0]?.code === 'outage') note('resumed', f.serverTime)
})
watch(feed, (next, old) => {
  if (next?.id !== old?.id || next?.live?.epoch !== old?.live?.epoch) {
    localEvents.value = []
    return
  }
  const a = old?.live?.weather,
    b = next?.live?.weather
  if (!next?.live?.capabilities.weather || !old?.live?.capabilities.weather || a?.rain == null || b?.rain == null)
    return
  if (b.at <= a.at || b.at - a.at > 30000) return
  if (a.rain === 0 && b.rain > 0) note('rainStart', b.at)
  if (a.rain > 0 && b.rain === 0) note('rainEnd', b.at)
})
