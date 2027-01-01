<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, shallowRef, watch } from 'vue'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { isTauri } from '@tauri-apps/api/core'
import { currentLanguage } from '../../i18n'
import { getCarLocalizedName } from '../../i18n/mappings'
import { formatTrackName } from '../../types/defaults'
import { tr } from '../deploy/agentDisplay'
import {
  controls,
  feed,
  weatherHistory,
  localEvents,
  connected,
  isLive,
  wall,
  clock,
  average,
  label,
  duration,
  dash,
  time,
  carNo,
  order,
  cup,
  type Standings,
  type Car,
  type Split
} from './model'
import WeatherStrip from './WeatherStrip.vue'
import CarDetail from './CarDetail.vue'

defineEmits(['deploy'])
const live = computed(() => feed.value?.live)
const config = computed(() => live.value?.config)
const session = computed(() => live.value?.session)
const timingLog = computed(() => {
  const source = live.value?.source
  if (source?.console) return tr('专服控制台', 'ACC console')
  if (source?.console === false) return tr('日志回退', 'Log fallback')
  switch (source?.splitLog || source?.lapLog || source?.joinLog) {
    case 'native': return 'server.log'
    case 'stdout': return 'ACCServerService.out.log'
    case 'stderr': return 'ACCServerService.err.log'
    default: return tr('专服日志', 'Server log')
  }
})
const results = computed(() => feed.value?.results.filter((f) => /_[PQR]\.json$/i.test(f)) || [])
const file = ref(''),
  final = shallowRef<Standings>(),
  loading = ref(false),
  message = ref('')
const tab = ref('table'),
  search = ref(''),
  model = ref(''),
  group = ref('')
const page = ref(0),
  compact = ref(false),
  auto = ref(true),
  showWeather = ref(true),
  showEvents = ref(true),
  expanded = ref(false)
const focus = ref<number>(),
  pinned = ref<number[]>([]),
  onlyPinned = ref(false)
const scroller = ref<HTMLElement>(),
  height = ref(0)
const idle = ref(false)
let requestId = 0
function resetBoard() {
  focus.value = undefined
  pinned.value = []
  onlyPinned.value = false
  page.value = 0
  tab.value = 'table'
  search.value = model.value = group.value = ''
  expanded.value = false
}
async function load(name: string) {
  const id = ++requestId
  file.value = name
  final.value = undefined
  loading.value = false
  message.value = ''
  resetBoard()
  if (!name || !controls.value) return
  loading.value = true
  try {
    const data = await controls.value.result(name)
    if (id === requestId) final.value = data
  } catch {
    if (id === requestId)
      message.value = tr(
        '无法读取这份成绩，请核对文件或重新连接。',
        'Cannot load results. Check the file or reconnect.'
      )
  } finally {
    if (id === requestId) loading.value = false
  }
}
async function download() {
  const id = requestId
  try {
    const saved = await controls.value?.download(file.value)
    if (saved && id === requestId) message.value = tr('已保存到 ', 'Saved to ') + saved
  } catch {
    if (id === requestId)
      message.value = tr('保存失败，请检查目标文件是否已存在。', 'Save failed. Check for an existing file.')
  }
}
let prevAuto: string | null | undefined
watch(
  () => [feed.value?.id, live.value?.epoch] as const,
  ([id, epoch], prev) => {
    if (id !== prev?.[0] || (epoch !== prev?.[1] && (!file.value || file.value === prevAuto)))
      void load(live.value?.result || '')
  },
  { immediate: true }
)
watch(
  () => live.value?.result,
  (name) => {
    prevAuto = name
    if (name && !file.value) void load(name)
  },
  { immediate: true }
)
const track = computed(() => final.value?.track || session.value?.track || config.value?.track || '')
const kind = computed(() => final.value?.kind || session.value?.kind)
const planned = computed(() => {
  const list = config.value?.sessions.filter((s) => s.kind === kind.value)
  return list?.length === 1 ? list[0] : undefined
})
const now = computed(() => {
  const f = feed.value
  return f?.serverTime ? f.serverTime + (connected.value ? Math.max(0, clock.value - f.received) : 0) : clock.value
})
const elapsed = computed(() => {
  const start = session.value?.started
  if (session.value?.phase === 'over' && !session.value.ended) return null
  if (final.value || !start || !live.value?.capabilities.log || !connected.value) return null
  if (stale.value && !(session.value?.estimated && feed.value?.service === 'running' && session.value.phase === 'active')) return null
  return Math.max(0, (session.value?.ended ?? now.value) - start)
})
const limit = computed(() => (planned.value?.minutes || 0) * 60000)
const remaining = computed(() =>
  elapsed.value == null || !limit.value ? null : Math.max(0, limit.value - elapsed.value)
)
const stale = computed(
  () => !connected.value || live.value?.source.state === 'stale' || live.value?.source.state === 'unavailable'
)
const status = computed(() => {
  if (!connected.value) return tr('连接中断', 'Disconnected')
  if (final.value) return tr('官方成绩', 'Official results')
  if (feed.value?.service !== 'running')
    return feed.value?.service === 'stopped'
      ? tr('专服已停止', 'Server stopped')
      : tr('专服状态待确认', 'Server status unknown')
  if (!live.value?.capabilities.log) return tr('无计时来源', 'No timing source')
  if (live.value?.source.state === 'stale') return tr('赛事记录已过期', 'Stale timing')
  if (live.value?.source.state === 'waiting') return tr('等待新赛事记录', 'Waiting for fresh records')
  if (session.value?.phase === 'over' && !live.value.result)
    return tr('赛段结束，暂无匹配成绩', 'Session over · no matched result')
  if (session.value?.phase) return label(session.value.phase)
  return isLive.value ? tr('收到赛况', 'Receiving events') : tr('等待赛事数据', 'Waiting for session data')
})
const ordered = computed(() =>
  order(
    file.value ? (final.value?.cars ?? []) : (live.value?.cars ?? []),
    !!final.value || !!live.value?.capabilities.position
  )
)
const modelName = (c: Car) => (c.model == null ? dash : getCarLocalizedName(c.model))
const fastest = computed(() => ordered.value.filter((c) => c.best != null).sort((a, b) => a.best! - b.best!)[0])
const reference = computed(() => {
  if (final.value || fastest.value) return
  return ordered.value.filter(c => c.unflaggedBest != null).sort((a, b) => a.unflaggedBest! - b.unflaggedBest!)[0]
})
const pendingValidity = computed(() => tr('无标记圈中的最快记录，有效性待赛后核实', 'Fastest unflagged lap, pending official results'))
// Never mix the current lap with the last completed lap in one row.
const currentLap = (c: Car) => !final.value && c.currentSplits?.some(v => v != null)
const sector = (c: Car, i: number) => currentLap(c) ? c.currentSplits?.[i] : c.splits[i]
const showSplit = computed(() => !final.value && !!live.value?.source.splitLog &&
  !!live.value?.cars.some(c => c.currentSplits))
const bestSectors = computed(() =>
  [0, 1, 2].map((i) => Math.min(...ordered.value.map((c) => c.bestSplits[i] ?? Infinity)))
)
function tone(v: Split | undefined, personal: Split | undefined, overall: Split | undefined) {
  return !v ? '' : v === overall ? 'purple' : v === personal ? 'green' : ''
}
const cars = computed(() =>
  ordered.value.filter(
    (c) =>
      (!model.value || modelName(c) === model.value) &&
      (!group.value || cup(c.cup) === group.value) &&
      [carNo(c), c.team, c.name, ...(c.drivers || [])]
        .join(' ')
        .toLowerCase()
        .includes(search.value.trim().toLowerCase())
  )
)
const filteredPenalties = computed(
  () =>
    final.value?.penalties.filter(
      (p) => cars.value.some((c) => c.id === p.id) || (!search.value && !model.value && !group.value)
    ) || []
)
const models = computed(() => [...new Set(ordered.value.map(modelName))].filter((n) => n !== dash))
const groups = computed(() => [...new Set(ordered.value.map((c) => cup(c.cup)))].filter((n) => n !== dash))
const selected = computed(() => ordered.value.find((c) => c.id === focus.value))
const rows = computed(() => Math.max(1, Math.floor((height.value - 39) / (compact.value ? 32 : 42))))
const pages = computed(() => Math.max(1, Math.ceil(cars.value.length / rows.value)))
const display = computed(() =>
  wall.value ? cars.value.slice(rows.value * page.value, rows.value * (page.value + 1)) : cars.value
)
const events = computed(() =>
  [...(live.value?.events || []), ...localEvents.value]
    .filter((e) => !onlyPinned.value || (e.id != null && pinned.value.includes(e.id)))
    .sort((a, b) => b.at - a.at)
    .slice(0, 100)
)
const carById = (id: Split) => ordered.value.find((c) => c.id === id)
const laps = computed(() =>
  tab.value === 'laps' ? cars.value.flatMap((car) => car.history.map((lap) => ({ car, lap }))) : []
)
const lapPage = ref(0)
const lapPages = computed(() => Math.max(1, Math.ceil(laps.value.length / 100)))
const visibleLaps = computed(() => laps.value.slice(lapPage.value * 100, (lapPage.value + 1) * 100))
watch([search, model, group, tab], () => {
  page.value = lapPage.value = 0
  if (scroller.value) scroller.value.scrollTop = 0
})
watch(
  [page, wall, lapPage, final],
  () => {
    if (scroller.value) scroller.value.scrollTop = 0
  },
  { flush: 'post' }
)
watch(pages, (v) => {
  if (page.value >= v) page.value = 0
})
const activeRows = computed(() => ordered.value.filter((c) => pinned.value.includes(c.id)))
function pin(id: number) {
  pinned.value = pinned.value.includes(id) ? pinned.value.filter((v) => v !== id) : [...pinned.value, id]
}
const hasTeam = computed(() => ordered.value.some((c) => c.team))
const latest = (c: Car) => c.history[c.history.length - 1]
let timer: number, hide: number
function moved() {
  idle.value = false
  clearTimeout(hide)
  if (wall.value)
    hide = window.setTimeout(() => {
      idle.value = true
    }, 3500)
}
async function fullscreen(value: boolean) {
  wall.value = value
  page.value = 0
  tab.value = 'table'
  moved()
  if (isTauri()) {
    try {
      await getCurrentWindow().setFullscreen(value)
    } catch {
      message.value = tr(
        '系统全屏不可用，已切换窗口内布局。',
        'Native fullscreen unavailable. Using in-window layout.'
      )
    }
  }
}
function key(e: KeyboardEvent) {
  if (e.key === 'F11') {
    e.preventDefault()
    if (!e.repeat) void fullscreen(!wall.value)
  }
  if (e.key === 'Escape') {
    if (focus.value != null) focus.value = undefined
    else if (wall.value) void fullscreen(false)
  }
}
let observer: ResizeObserver
onMounted(() => {
  window.addEventListener('keydown', key)
  observer = new ResizeObserver(([entry]) => {
    height.value = entry.contentRect.height
  })
  if (scroller.value) observer.observe(scroller.value)
  timer = window.setInterval(() => {
    if (wall.value && auto.value && !selected.value) page.value = (page.value + 1) % pages.value
  }, 10000)
})
watch(scroller, (v, prev) => {
  if (prev) observer?.unobserve(prev)
  if (v) observer?.observe(v)
})
onUnmounted(() => {
  window.removeEventListener('keydown', key)
  observer?.disconnect()
  clearInterval(timer)
  clearTimeout(hide)
  if (wall.value) void fullscreen(false)
})
</script>
<template>
  <div class="timing" :class="{ compact, wide: wall, idle: wall && idle }" @mousemove="moved">
    <div class="tools">
      <b v-if="wall" class="wordmark">ACC PITWALL</b>
      <select
        v-if="controls?.servers.length && !wall"
        :value="controls.selected"
        :disabled="controls.busy"
        :aria-label="tr('选择服务器', 'Server')"
        @change="controls.select(($event.target as HTMLSelectElement).value)"
      >
        <option v-for="s in controls.servers" :key="s.value" :value="s.value">{{ s.label }}</option>
      </select>
      <select
        v-if="(results.length || file) && live && !wall"
        :value="file"
        :disabled="!connected"
        :aria-label="tr('查看赛段', 'Session')"
        @change="load(($event.target as HTMLSelectElement).value)"
      >
        <option value="">{{ tr('当前赛事', 'Current session') }}</option>
        <option v-for="f in results" :key="f" :value="f">{{ f }}</option>
      </select>
      <button v-if="final" :disabled="!connected" @click="download">↓ JSON</button>
      <span class="fill" />
      <span v-if="feed" class="indicator" :class="{ green: isLive && !final, invalid: !connected }">
        {{ isLive && !final ? '● LIVE · ' : '' }}{{ status }}
      </span>
      <button v-if="wall" :aria-pressed="auto" @click="auto = !auto">{{ tr('自动翻页', 'Auto page') }}</button>
      <button v-if="wall" :aria-pressed="showWeather" @click="showWeather = !showWeather">
        {{ tr('天气', 'Weather') }}
      </button>
      <button v-if="wall" :aria-pressed="showEvents" @click="showEvents = !showEvents">
        {{ tr('动态', 'Events') }}
      </button>
      <button :aria-pressed="compact" @click="compact = !compact">{{ tr('紧凑', 'Compact') }}</button>
      <button @click="fullscreen(!wall)" title="F11">
        {{ wall ? tr('退出大屏', 'Exit wall') : tr('⛶ 大屏', '⛶ Fullscreen') }}
      </button>
    </div>
    <div v-if="message" class="note" role="status">
      {{ message }} <button v-if="file && !final" @click="load(file)">{{ tr('重试', 'Retry') }}</button
      ><button @click="message = ''">×</button>
    </div>
    <div v-if="!feed || !live" class="empty slab">
      <svg viewBox="0 0 80 64" width="82" fill="none" stroke="currentColor" stroke-width="2.5">
        <circle cx="40" cy="36" r="24" />
        <path d="M33 5h14M40 5v7M57 18l5-5M40 36l10-10M9 26h15M4 36h18M9 46h15" />
      </svg>
      <h3>
        {{
          feed
            ? tr('此 Agent 暂未提供赛事数据', 'Timing unavailable on this Agent')
            : tr('连接专服，查看比赛进程', 'Connect to a race server')
        }}
      </h3>
      <p>
        {{
          feed
            ? tr('需要 Agent 1.2.0 或更高版本。当前版本 ', 'Requires Agent 1.2.0 or newer. Current version ') +
              feed.version
            : tr(
                '从服务器部署页面选择已配对的 Agent，或添加新服务器。',
                'Select a paired Agent or add a server under Deployment.'
              )
        }}
      </p>
      <button @click="$emit('deploy')">{{ tr('前往服务器部署', 'Open deployment') }} →</button>
    </div>
    <div v-else-if="file && !final" class="empty slab">
      {{ loading ? tr('正在读取官方成绩…', 'Loading official results…') : tr('成绩不可用', 'Results unavailable')
      }}<button @click="load('')">{{ tr('返回当前赛事', 'Current session') }}</button>
    </div>
    <template v-else>
      <div v-if="!connected" class="note" role="alert">
        {{ tr('连接中断，保留最后收到的记录。', 'Connection lost. Showing the last snapshot.') }}
      </div>
      <div v-if="!final && (config?.dump === 0 || !config?.directory)" class="note">
        {{
          config?.dump === 0
            ? tr('未启用赛后成绩输出', 'Result export disabled')
            : tr('请检查专服 results 目录', 'Check the server results folder')
        }}
      </div>
      <section class="slab summary">
        <div class="circuit">
          <small
            >{{
              final
                ? tr('最终成绩', 'FINAL')
                : session?.track
                  ? tr('比赛赛道', 'CIRCUIT')
                  : tr('计划赛道', 'PLANNED TRACK')
            }}　{{ label(kind) }}</small
          >
          <h3>{{ track ? formatTrackName(track, currentLanguage) : dash }}</h3>
          <small v-if="final">{{
            final.wet == null ? file : final.wet ? tr('湿地赛段', 'Wet session') : tr('非湿地赛段', 'Dry session')
          }}</small>
          <small v-else>{{ config?.name }}</small>
        </div>
        <div v-if="!final">
          <small>{{ tr('预计剩余', 'Est. remaining') }}</small
          ><b>{{ duration(remaining) }}</b>
        </div>
        <div v-if="!final">
          <small>{{ session?.estimated ? tr('预计已用', 'Est. elapsed') : tr('观测用时', 'Observed time') }}</small
          ><b>{{ duration(elapsed) }}</b>
        </div>
        <div>
          <small>{{ final ? tr('参赛车辆', 'Entries') : tr('已观测在线 / 上限', 'Seen online / slots') }}</small
          ><b>{{ final ? ordered.length : (session?.online ?? dash) + ' / ' + (config?.maxCars ?? dash) }}</b>
        </div>
        <div v-if="reference" :title="pendingValidity">
          <small>{{ tr('参考最快', 'Provisional best') }}　{{ carNo(reference) }}</small>
          <b>{{ time(reference.unflaggedBest) }}<sup>?</sup></b>
        </div>
        <div v-else>
          <small
            >{{ final ? tr('全场最快圈', 'Session best') : tr('已观测最佳', 'Observed best') }}　{{
              carNo(fastest)
            }}</small
          ><b :class="{ purple: fastest }">{{ time(fastest?.best) }}</b>
        </div>
        <div v-if="!final && config?.sessions.length" class="schedule">
          <span v-for="(s, i) in config.sessions" :key="i" :class="{ current: s === planned }"
            >{{ label(s.kind) }} {{ s.minutes ?? dash }} min · ×{{ s.multiplier ?? dash }}</span
          >
        </div>
        <div v-if="remaining != null" class="progress">
          <i :style="{ width: 100 * (1 - remaining / limit) + '%' }" />
        </div>
      </section>
      <WeatherStrip
        v-if="!final && (!wall || showWeather)"
        :live="live"
        :now="now"
        :stale="!connected"
        :history="weatherHistory"
      />
      <div v-if="activeRows.length" class="pins">
        <button v-for="c in activeRows" :key="c.id" @click="focus = c.id">
          ★ {{ carNo(c) }}　{{ c.name }}　P{{ c.pos ?? dash }}　{{ time(c.last) }}
        </button>
      </div>
      <section class="slab board">
        <div class="filters">
          <template v-if="final && !wall">
            <button
              v-for="item in [
                ['table', tr('最终排名', 'Standings')],
                ['laps', tr('逐圈成绩', 'Laps')],
                ['penalties', tr('处罚记录', 'Penalties')],
                ['drivers', tr('车手统计', 'Drivers')]
              ]"
              :key="item[0]"
              :aria-pressed="tab === item[0]"
              @click="tab = item[0]"
            >
              {{ item[1] }}
            </button>
          </template>
          <strong v-else
            >{{ final ? tr('最终排名', 'Standings') : tr('实时计时', 'Live Timing') }}　{{ cars.length }}</strong
          >
          <small v-if="!final">{{
            live.capabilities.laps
              ? tr('本圈分段随记录更新 · 仅统计已观测记录', 'Live sectors · observed laps only')
              : live.source.splitLog
                ? tr('已收到分段，等待完圈', 'Splits received · waiting for laps')
                : cars.length && live.capabilities.log
                  ? tr('已收到车辆记录，暂无计时', 'Cars detected · no timing yet')
                  : tr('等待完圈记录', 'Waiting for laps')
          }}</small>
          <span class="fill" />
          <template v-if="wall && pages > 1"
            ><button @click="page = (page + pages - 1) % pages">‹</button>{{ page + 1 }} / {{ pages
            }}<button @click="page = (page + 1) % pages">›</button></template
          >
          <select v-if="groups.length" v-model="group" :aria-label="tr('杯赛', 'Cup')">
            <option value="">{{ tr('全部组别', 'All cups') }}</option>
            <option v-for="g in groups" :key="g">{{ g }}</option>
          </select>
          <select v-if="models.length" v-model="model" :aria-label="tr('车型', 'Car model')">
            <option value="">{{ tr('全部车型', 'All models') }}</option>
            <option v-for="m in models" :key="m">{{ m }}</option>
          </select>
          <input
            type="search"
            v-model="search"
            :placeholder="tr('搜索车号、车手或车队', 'Number, driver, team')"
          />
        </div>
        <div class="scroll" ref="scroller" :class="{ muted: stale && !final }">
          <table v-if="tab === 'table'" class="standings">
            <thead>
              <tr>
                <th>POS</th>
                <th>NO.</th>
                <th class="left">{{ tr('车手', 'DRIVER') }}</th>
                <th v-if="hasTeam" class="left team">{{ tr('车队', 'TEAM') }}</th>
                <th class="left">{{ tr('车型', 'CAR') }}</th>
                <th v-if="groups.length" class="team">CUP</th>
                <th>{{ tr('圈数', 'LAP') }}</th>
                <th v-if="showSplit" :title="tr('本圈最近通过的计时段用时', 'Latest timed sector this lap')">{{ tr('最新分段', 'SPLIT') }}</th>
                <th>{{ tr('上一圈', 'LAST') }}</th>
                <th>{{ tr('最佳圈', 'BEST') }}</th>
                <th v-for="n in 3" :key="n">S{{ n }}</th>
              </tr>
            </thead>
            <TransitionGroup tag="tbody" name="rank">
              <tr
                v-for="c in display"
                :key="c.id"
                tabindex="0"
                @keydown.enter="focus = c.id"
                :class="{ pinned: pinned.includes(c.id), muted: c.online === false }"
                @click="focus = c.id"
              >
                <td>{{ c.pos ?? dash }}</td>
                <td>
                  <b>{{ carNo(c) }}</b>
                </td>
                <td class="left name" :title="c.name">
                  <span v-if="c.name">{{ c.name }}</span
                  ><small v-else-if="c.roster && c.drivers?.length" :title="c.drivers.join(' / ')"
                    >{{ tr('报名', 'Entry') }} · {{ c.drivers.join(' / ') }}</small
                  ><span v-else>{{ dash }}</span> <small v-if="c.online === false">{{ tr('离线', 'OFF') }}</small>
                </td>
                <td v-if="hasTeam" class="left team" :title="c.team">{{ c.team || dash }}</td>
                <td class="left car" :title="modelName(c)">{{ modelName(c) }}</td>
                <td v-if="groups.length" class="team">{{ cup(c.cup) }}</td>
                <td>{{ c.laps ?? dash }}</td>
                <td v-if="showSplit">{{ time(c.lastSplit) }}</td>
                <td>
                  <span
                    :key="c.laps ?? 0"
                    :class="
                      latest(c)?.valid === false && latest(c)?.time === c.last
                        ? 'invalid'
                        : tone(c.last, c.best, fastest?.best)
                    "
                    >{{ time(c.last)
                    }}<sup
                      v-if="latest(c)?.valid === false && latest(c)?.time === c.last"
                      :title="tr('无效圈', 'Invalid lap')"
                    >
                      ×</sup
                    ><sup
                      v-else-if="c.last && latest(c)?.valid == null && !final"
                      :title="tr('有效性未知', 'Validity unknown')"
                    >
                      ?</sup
                    ></span
                  >
                </td>
                <td v-if="!final && c.best == null && c.unflaggedBest != null" :title="pendingValidity">
                  {{ time(c.unflaggedBest) }}<sup>?</sup>
                </td>
                <td v-else :class="tone(c.best, null, fastest?.best)">{{ time(c.best) }}</td>
                <td v-for="i in [0, 1, 2]" :key="i"
                  :title="currentLap(c) ? tr('本圈分段', 'Current lap') : tr('上一圈分段', 'Last lap')"
                  :class="currentLap(c) ? 'current-sector' : tone(c.splits[i], c.bestSplits[i], bestSectors[i])">
                  {{ time(sector(c, i)) }}
                </td>
              </tr>
            </TransitionGroup>
          </table>
          <table v-else-if="tab === 'laps'">
            <thead>
              <tr>
                <th>NO.</th>
                <th>{{ tr('车手', 'Driver') }}</th>
                <th>LAP</th>
                <th>{{ tr('圈速', 'Time') }}</th>
                <th>S1</th>
                <th>S2</th>
                <th>S3</th>
                <th>{{ tr('有效', 'Valid') }}</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="{ car, lap } in visibleLaps" :key="car.id + '-' + lap.number">
                <td>{{ carNo(car) }}</td>
                <td>{{ car.drivers?.[lap.driver ?? -1] || dash }}</td>
                <td>{{ lap.number }}</td>
                <td :class="{ invalid: lap.valid === false }">{{ time(lap.time) }}</td>
                <td v-for="i in [0, 1, 2]" :key="i">{{ time(lap.splits[i]) }}</td>
                <td>{{ lap.valid == null ? dash : lap.valid ? '✓' : '×' }}</td>
              </tr>
            </tbody>
          </table>
          <table v-else-if="tab === 'drivers'">
            <thead>
              <tr>
                <th>NO.</th>
                <th>{{ tr('车手', 'Driver') }}</th>
                <th>{{ tr('驾驶时间', 'Drive time') }}</th>
                <th>{{ tr('完圈记录', 'Recorded laps') }}</th>
                <th>{{ tr('近五圈均值', 'Avg. 5 valid') }}</th>
                <th>{{ tr('未完成强制进站', 'Missing stops') }}</th>
              </tr>
            </thead>
            <tbody>
              <template v-for="c in cars" :key="c.id"
                ><tr v-for="(d, i) in c.drivers" :key="i">
                  <td>{{ carNo(c) }}</td>
                  <td>{{ d || dash }}</td>
                  <td>{{ duration(c.driverTimes?.[i]) }}</td>
                  <td>{{ c.history.filter((l) => l.driver === i).length }}</td>
                  <td>{{ average(c.history.filter((l) => l.driver === i)) }}</td>
                  <td>{{ c.missingPit ?? dash }}</td>
                </tr></template
              >
            </tbody>
          </table>
          <table v-else>
            <thead>
              <tr>
                <th>NO.</th>
                <th>{{ tr('原因', 'Reason') }}</th>
                <th>{{ tr('处罚', 'Penalty') }}</th>
                <th>{{ tr('数值', 'Value') }}</th>
                <th>{{ tr('判罚圈', 'Issued') }}</th>
                <th>{{ tr('解除圈', 'Cleared') }}</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="(p, i) in filteredPenalties" :key="i">
                <td>{{ carNo(carById(p.id)) }}</td>
                <td>{{ p.reason }}</td>
                <td>{{ p.type }}</td>
                <td>{{ p.value ?? dash }}</td>
                <td>{{ p.lap ?? dash }}</td>
                <td>{{ p.cleared ?? dash }}</td>
              </tr>
            </tbody>
          </table>
          <div
            class="nothing"
            v-if="
              loading ||
              !cars.length ||
              (tab === 'penalties' && !filteredPenalties.length) ||
              (tab === 'laps' && !laps.length)
            "
          >
            {{
              loading
                ? tr('正在读取成绩…', 'Reading results…')
                : !ordered.length && !final
                  ? live?.source.console
                    ? tr('控制台已连接，等待车辆加入', 'Console connected. Waiting for cars.')
                    : tr('等待专服写入车辆记录，日志可能延迟', 'Waiting for the server to write car records. Logs may be delayed.')
                  : tr('没有匹配记录', 'No matching records')
            }}
          </div>
        </div>
        <div class="foot">
          <small>{{
            final ? file : timingLog + tr(' · — 暂无数据 · ? 有效性未知', ' · — unavailable · ? unverified')
          }}</small>
          <small v-if="!final && (live.source.nativeDelayMs ?? 0) >= 10000" class="delay">
            {{ tr('主日志最近一批延迟约', 'Latest main log batch delay ≈') }} {{ duration(live.source.nativeDelayMs) }}
          </small>
          <template v-if="tab === 'laps' && lapPages > 1"
            ><button :disabled="!lapPage" @click="lapPage--">‹</button>{{ lapPage + 1 }} / {{ lapPages
            }}<button :disabled="lapPage + 1 >= lapPages" @click="lapPage++">›</button></template
          >
          <small v-else-if="!final && live.source.at"
            >{{ tr('上次收到记录', 'Last received') }} {{ new Date(live.source.at).toLocaleTimeString() }}</small
          >
          <small v-else-if="final">{{ tr('点击车辆查看详情', 'Select a car for details') }}</small>
        </div>
      </section>
      <section v-if="!final && (!wall || showEvents)" class="slab events">
        <div class="bar">
          <button @click="expanded = !expanded">
            {{ tr('赛事动态', 'Race events') }} {{ events.length }} {{ expanded ? '⌄' : '⌃' }}
          </button>
          <button v-if="expanded" :aria-pressed="onlyPinned" @click="onlyPinned = !onlyPinned">
            {{ tr('仅关注车辆', 'Following only') }}
          </button>
          <small v-if="!events.length">{{ tr('等待事件', 'Waiting for events') }}</small>
        </div>
        <div class="event-list">
          <p
            v-for="(e, i) in events.slice(0, expanded ? 100 : 1)"
            :key="i"
            :class="{ purple: e.code === 'fastest', green: e.code === 'personal' }"
          >
            <small>{{ new Date(e.at).toLocaleTimeString() }}</small> {{ e.id != null ? carNo(carById(e.id)) : '' }}
            {{ label(e.code) }} {{ e.time ? time(e.time) : '' }}
          </p>
        </div>
      </section>
      <CarDetail
        v-if="selected"
        :car="selected"
        :final="!!final"
        :penalties="final?.penalties ?? []"
        :pinned="pinned.includes(selected.id)"
        @close="focus = undefined"
        @pin="pin(selected.id)"
      />
    </template>
  </div>
</template>
<style scoped src="./board.css"></style>
