<script setup>
import { plans as schedules } from './plans'
import { track } from './analytics'
import { computed, ref } from 'vue'
import Icon from './Icon.vue'
const props = defineProps({ en: Boolean })
const t = (zh, english) => (props.en ? english : zh)
const selection = ref(1)
const plans = computed(() => [
  {
    name: t('自由练习', 'Practice'),
    ...schedules[0],
    intro: t(
      '周中约车，留一小时熟悉线路。把赛道和天气存成预设，下次练车直接载入。',
      'Give the team an hour to learn the racing line. Save the track and weather as a preset for the next practice night.',
    ),
  },
  {
    name: t('冲刺赛', 'Sprint'),
    ...schedules[1],
    intro: t(
      '周五晚上也能跑完一场比赛。先热身，再用十分钟争夺杆位，最后用半小时决出胜负。',
      'Fit a race into Friday night. Warm up, fight for pole in ten minutes, then settle it over a half-hour sprint.',
    ),
  },
  {
    name: t('耐力赛', 'Endurance'),
    ...schedules[2],
    intro: t(
      '三小时接力，先按车队导入名单，再核对换人和进站规则，让每位车手都知道自己的任务。',
      'For a three-hour relay, group drivers by team and check the driver swap and pit stop rules before the first stint.',
    ),
  },
])
const plan = computed(() => plans.value[selection.value])
function select(n) {
  if (n === selection.value) return
  selection.value = n
  track('schedule-select', { plan: plan.value.id })
}
</script>
<template>
  <section id="weekend">
    <div class="wrap">
      <small><i></i>{{ t('赛程示例', 'SAMPLE SCHEDULES') }}</small>
      <h2>{{ t('今晚，跑哪一场？', 'What’s on the grid tonight?') }}</h2>
      <div class="plans">
        <button
          v-for="(item, n) in plans"
          :key="item.track"
          :aria-pressed="selection === n"
          @click="select(n)"
        >
          {{ item.name }}
        </button>
      </div>
      <div class="schedule" aria-live="polite">
        <h3 :key="plan.track"><Icon name="flag" />{{ plan.track }}</h3>
        <p :key="selection">{{ plan.intro }}</p>
        <div class="stints" aria-hidden="true">
          <span
            v-for="(minutes, i) in plan.minutes"
            :key="i"
            :style="{ flexGrow: minutes }"
          ></span>
        </div>
        <div class="timing">
          <div v-for="(value, n) in plan.minutes" :key="n">
            <span>{{
              [
                t('练习', 'Practice'),
                t('排位', 'Qualifying'),
                t('正赛', 'Race'),
              ][n]
            }}</span>
            <strong :key="value">{{ value || '—' }}</strong>
            {{ value ? t('分钟', 'min') : '' }}
          </div>
        </div>
        <a
          class="edit-plan"
          :href="t('/demo/', '/en/demo/') + '?plan=' + plan.id"
          @click="track('demo-open', { placement: 'schedule', plan: plan.id })"
        >
          {{ t('用 Pitwall 编辑这场比赛', 'Edit this weekend in Pitwall') }} →
        </a>
      </div>
    </div>
  </section>
</template>
<style scoped>
.edit-plan {
  display: inline-block;
  font-weight: 600;
  margin-top: 26px;
  padding: 10px 0;
  border-bottom: 2px solid #f91932;
}
.edit-plan:hover {
  color: #ff737c;
}
#weekend {
  background: #000 url('/night.webp') center right/cover no-repeat;
  color: white;
  padding: clamp(64px, 6vw, 118px) 0;
}
h2 {
  margin: 22px 0 30px;
  font-size: clamp(30px, 3vw, 56px);
}
.plans {
  display: flex;
  gap: 24px;
}
.plans button {
  padding: 8px 0 12px;
  color: #bbb;
  border-bottom: 3px solid transparent;
  font-weight: bold;
}
.plans button[aria-pressed='true'],
.plans button:hover {
  border-color: #f91932;
  color: white;
}
.schedule {
  max-width: min(39vw, 490px);
}
h3 {
  display: flex;
  align-items: center;
  gap: 12px;
  font-size: 22px;
  margin: 32px 0 0;
}
h3 svg {
  color: #ff3644;
}
p {
  color: #c5c6ca;
  font-size: 16px;
  min-height: 5.4em;
}
.timing {
  display: grid;
  grid-template-columns: repeat(3, 1fr);

  padding-top: 20px;
  font-size: 13px;
  color: #bbb;
}
.timing span {
  display: block;
  margin-bottom: 8px;
}
strong {
  font: italic bold 34px Arial;
  color: white;
}
@media (max-width: 1150px) {
  #weekend {
    background-image:
      linear-gradient(90deg, #000 15%, #000d 40%, transparent 68%),
      url('/night.webp');
    background-position: 80% center;
  }
  .schedule {
    max-width: 46vw;
  }
}
@media (max-width: 850px) {
  #weekend {
    padding: 45px 0 50vw;
    background:
      linear-gradient(black, transparent 35%) bottom/100% 55vw no-repeat,
      url('/night.webp') right bottom/auto 55vw no-repeat black;
  }
  .schedule {
    max-width: 100%;
  }
  .plans {
    gap: 18px;
    font-size: 15px;
  }
}
</style>
