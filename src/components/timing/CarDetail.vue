<script setup lang="ts">
import { computed } from 'vue'
import { tr } from '../deploy/agentDisplay'
import { getCarLocalizedName } from '../../i18n/mappings'
import { time, duration, average, carNo, dash, type Car, type Penalty } from './model'
import TrendLine from './TrendLine.vue'
const props = defineProps<{ car: Car; pinned: boolean; final: boolean; penalties: Penalty[] }>()
defineEmits(['close', 'pin'])
const laps = computed(() => props.car.history.slice(-20))
</script>
<template>
  <aside class="drawer" :aria-label="tr('车辆详情', 'Car details')">
    <header>
      <h3>{{ carNo(car) }}　{{ car.name }}</h3>
      <button @click="$emit('close')" :aria-label="tr('关闭', 'Close')">✕</button>
    </header>
    <p>{{ car.model == null ? dash : getCarLocalizedName(car.model) }} · {{ car.team || dash }}</p>
    <button @click="$emit('pin')">
      {{ pinned ? tr('★ 取消关注', '★ Unfollow') : tr('☆ 关注此车', '☆ Follow') }}
    </button>
    <dl>
      <dt>{{ tr('排名 / 圈数', 'Position / laps') }}</dt>
      <dd>{{ car.pos ?? dash }} / {{ car.laps ?? dash }}</dd>
      <dt>{{ tr('最佳圈', 'Best') }}</dt>
      <dd>{{ time(car.best) }}</dd>
      <template v-if="!final && car.best == null && car.unflaggedBest != null">
        <dt>{{ tr('参考最快（待核实）', 'Provisional best') }}</dt>
        <dd>{{ time(car.unflaggedBest) }}?</dd>
      </template>
      <dt>{{ tr('上一圈', 'Last') }}</dt>
      <dd>{{ time(car.last) }}</dd>
      <dt>{{ tr('近 5 个有效圈均值', 'Last 5 valid laps') }}</dt>
      <dd>{{ average(car.history) }}</dd>
      <template v-for="n in 3" :key="n"
        ><dt>{{ tr('最快分段', 'Best sector') }} S{{ n }}</dt>
        <dd>{{ time(car.bestSplits[n - 1]) }}</dd></template
      >
      <template v-if="final"
        ><dt>{{ tr('总用时', 'Total time') }}</dt>
        <dd>{{ duration(car.total) }}</dd>
        <dt>{{ tr('未完成强制进站', 'Missing stops') }}</dt>
        <dd>{{ car.missingPit ?? dash }}</dd></template
      >
    </dl>
    <small v-if="!final">{{
      tr('仅统计接入后收到的记录，圈数为已观测完圈数。', 'Counts reflect observed laps since monitoring began.')
    }}</small>
    <TrendLine
      :series="[laps.map((l) => (l.time == null ? null : l.time / 1000))]"
      :labels="[tr('最近圈速', 'Recent laps')]"
      unit="s"
    />
    <p v-for="lap in [...laps].reverse()" :key="lap.number" class="line" :class="{ invalid: lap.valid === false }">
      <span>L{{ lap.number }}</span
      ><span>{{
        lap.valid === false
          ? tr('无效', 'Invalid')
          : lap.valid == null
            ? tr('待核实', 'Unverified')
            : lap.time === car.best
              ? 'BEST'
              : ''
      }}</span>
      {{ time(lap.time) }}
    </p>
    <div v-if="car.drivers?.length">
      <h4>{{ car.roster ? tr('报名名单 · 按车号匹配', 'Roster by car number') : tr('车组', 'Drivers') }}</h4>
      <p v-for="(name, i) in car.drivers" :key="i" class="line">
        {{ name }} <span>{{ duration(car.driverTimes?.[i]) }}</span>
      </p>
    </div>
    <p v-for="(p, i) in penalties.filter((p) => p.id === car.id)" :key="i" class="invalid">
      L{{ p.lap }} · {{ p.type }} · {{ p.reason }}
    </p>
  </aside>
</template>
<style scoped>
.drawer {
  position: absolute;
  inset: 0 0 0 auto;
  width: min(360px, 100%);
  padding: 18px;
  overflow: auto;
  background: var(--win11-surface);
  z-index: 5;
  box-shadow: -8px 0 36px #0004;
  border: 1px solid var(--win11-border);
  border-radius: 9px;
  overflow-wrap: anywhere;
}
header,
.line {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
}
h3 {
  font-size: 18px;
  font-weight: 600;
}
dl {
  display: grid;
  grid-template-columns: 1fr auto;
  gap: 6px;
  margin: 14px 0;
}
dd {
  text-align: right;
  font-weight: 600;
}
dt,
.line span {
  color: var(--win11-text-secondary);
}
p,
.trend,
h4 {
  margin: 10px 0;
}
.line {
  font-size: 13px;
}
</style>
