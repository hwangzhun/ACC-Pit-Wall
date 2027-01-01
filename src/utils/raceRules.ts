import type { AllConfigs, EventRules } from '../types/configuration'
import { defaultEventRules } from '../types/defaults'
import { currentLanguage } from '../i18n'

const text = (zh: string, en: string) => (currentLanguage.value === 'zh' ? zh : en)
const durationKeys = ['driverStintTimeSec', 'maxTotalDrivingTime', 'pitWindowLengthSec'] as const

// Older desktop presets used 0 for unlimited and 0 for fastest lap.
// Leave other invalid values visible to validation instead of silently changing a race.
export function normalizeRules(input?: Partial<EventRules>): EventRules {
  const rules = { ...defaultEventRules(), ...input }
  for (const key of durationKeys) if (rules[key] === 0) rules[key] = -1
  if (rules.qualifyStandingType === 0) rules.qualifyStandingType = 1
  return rules
}

export function raceTime(seconds: number) {
  const m = Math.floor(seconds / 60)
  const s = seconds % 60
  return (
    [m && text(m + ' 分钟', m + ' min'), s && text(s + ' 秒', s + ' s')].filter(Boolean).join(' ') ||
    text('0 秒', '0 s')
  )
}

type RaceConfig = Pick<AllConfigs, 'event' | 'eventRules'> &
  Partial<Pick<AllConfigs, 'configuration' | 'settings'>>
const integer = (n: number, min = 0) => Number.isSafeInteger(n) && n >= min && n <= 2147483647

// ACC Server Admin Handbook 1.10.2, III.2.3–4. Only R sessions consume the
// driving budget. Overtime is a possible extension, not guaranteed race time.
export function checkRaceRules({ event, eventRules: r }: RaceConfig) {
  const errors: string[] = []
  const warnings: string[] = []
  const fields: Partial<Record<keyof EventRules, string>> = {}
  const {
    mandatoryPitstopCount: stops,
    maxDriversCount: drivers,
    driverStintTimeSec: stint,
    maxTotalDrivingTime: total,
    pitWindowLengthSec: window,
  } = r
  const sessions = Array.isArray(event.sessions) ? event.sessions : []
  const races = sessions.filter((s) => s.sessionType === 'R' && integer(s.sessionDurationMinutes, 1))
  const overtime = event.sessionOverTimeSeconds
  const invalidDuration = sessions.some((s) => !integer(s.sessionDurationMinutes, 1))
  if (!sessions.some((s) => s.sessionType === 'P' || s.sessionType === 'Q'))
    errors.push(
      text(
        '请在赛事配置中添加至少一节练习或排位赛。',
        'Add a practice or qualifying session in Event settings.',
      ),
    )
  if (invalidDuration)
    errors.push(
      text('各阶段时长必须为正整数分钟。', 'Each session must last a positive whole number of minutes.'),
    )
  if (!integer(overtime))
    errors.push(
      text('每节延长时间必须是非负整数秒。', 'Overtime must be a non-negative whole number of seconds.'),
    )

  const eventErrors = errors.length
  const fixTab: 'event' | 'eventRules' = errors.length ? 'event' : 'eventRules'
  if (![1, 2].includes(r.qualifyStandingType))
    fields.qualifyStandingType = text('请重新选择排位方式。', 'Choose a qualifying mode.')
  if (!integer(stops))
    fields.mandatoryPitstopCount = text(
      '强制进站次数必须是非负整数。',
      'Mandatory stops must be a non-negative integer.',
    )
  if (!integer(drivers, 1))
    fields.maxDriversCount = text(
      '单车至少需要 1 名车手，请填正整数。',
      'Enter at least one driver as a whole number.',
    )
  if (!integer(r.tyreSetCount))
    fields.tyreSetCount = text('轮胎套数必须是非负整数。', 'Tyre sets must be a non-negative integer.')
  for (const key of durationKeys) {
    if (r[key] !== -1 && !integer(r[key], 1))
      fields[key] = text('时长无效，请重新填写或清空。', 'Invalid duration. Enter a positive time or clear it.')
  }
  if (window > 0 && stops !== 1)
    fields.pitWindowLengthSec = text(
      '进站窗口仅适用于强制进站 1 次，请清空窗口或调整次数。',
      'A pit window requires exactly one mandatory stop. Clear the window or change the count.',
    )
  if (window > 0 && stops === 1 && races.some((s) => window > s.sessionDurationMinutes * 60))
    fields.pitWindowLengthSec = text(
      '进站窗口不能超过最短正赛时长。',
      'The pit window exceeds the shortest race.',
    )
  if (stint > 0 !== total > 0) {
    const key = stint > 0 ? 'maxTotalDrivingTime' : 'driverStintTimeSec'
    fields[key] = text('请同时设置单次和总驾驶上限，或同时留空。', 'Set both driving limits or clear both.')
  }
  errors.push(...new Set(Object.values(fields)))
  if (
    !stops &&
    (r.isMandatoryPitstopRefuellingRequired ||
      r.isMandatoryPitstopTyreChangeRequired ||
      r.isMandatoryPitstopSwapDriverRequired)
  )
    errors.push(
      text(
        '强制进站项目已启用，请设置进站次数或关闭对应项目。',
        'Set a stop count or turn off mandatory stop requirements.',
      ),
    )
  if (r.isMandatoryPitstopSwapDriverRequired && drivers < 2)
    errors.push(text('强制换人至少需要 2 名车手。', 'Mandatory swaps require at least two drivers.'))
  if (r.isMandatoryPitstopRefuellingRequired && !r.isRefuellingAllowedInRace)
    errors.push(
      text('强制加油与正赛禁止加油冲突。', 'Mandatory refuelling conflicts with the race refuelling ban.'),
    )

  const plans = races.map((race, index) => {
    const label = text('正赛', 'Race') + (races.length > 1 ? ' ' + (index + 1) : '')
    const seconds = race.sessionDurationMinutes * 60
    const budget = seconds + (integer(overtime) ? overtime : 0)
    const crew = integer(drivers, 1) ? drivers : 1
    const perDriver = Math.ceil(budget / crew)
    if (integer(total, 1) && integer(drivers, 1)) {
      const capacity = total * drivers
      if (capacity < seconds) {
        const min = raceTime(Math.ceil(seconds / drivers))
        warnings.push(
          text(
            `${label} ${raceTime(seconds)}，满编仅能驾驶 ${raceTime(capacity)}。每人总上限至少设为 ${min}，或增加车手。`,
            `${label} lasts ${raceTime(seconds)}. Full crew covers ${raceTime(capacity)}. Allow at least ${min} per driver or add drivers.`,
          ),
        )
      } else if (capacity < budget) {
        warnings.push(
          text(
            `${label}若用满超时，车队还差 ${raceTime(budget - capacity)}。建议每人预留至 ${raceTime(perDriver)}。`,
            `${label} with full overtime would be short by ${raceTime(budget - capacity)}. Allow ${raceTime(perDriver)} per driver.`,
          ),
        )
      }
    }
    return { label, seconds, budget, perDriver }
  })
  if (!races.length && (stops > 0 || stint > 0 || total > 0))
    warnings.push(text('尚未安排正赛，无法核算驾驶时长。', 'Add a race to check driving limits.'))
  if (stint > 0 && total > 0 && stint > total)
    warnings.push(
      text(
        '单次上限高于总上限，实际按车手剩余总时长计时。',
        'Remaining total time takes precedence over the longer stint limit.',
      ),
    )
  return { eventErrors, errors, warnings, fields, plans, fixTab }
}
