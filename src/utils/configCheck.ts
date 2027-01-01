import type { AllConfigs, Entry, EntryList, BopEntry } from '../types/configuration'
import {
  defaultSettings,
  defaultEvent,
  defaultConfiguration,
  defaultAssistRules,
  defaultEntryList,
  defaultBop,
  defaultEventRules,
  TRACKS,
  CAR_GROUPS,
} from '../types/defaults'
import { tr } from '../i18n'
import { getCarClass } from '../components/bop/utils'
import { checkRaceRules, normalizeRules } from './raceRules'

export type Tab = keyof AllConfigs
export type Issue = { tab: Tab; message: string; warning: boolean; field?: string }
export const isPublic = (c: AllConfigs) => c.configuration.registerToLobby === 1 && !c.settings.password
// Server Admin Handbook 1.10.2, IX.1, Private server slots. Unknown tracks have no inferred capacity.
const slots: Record<string, number> = {
  monza: 60,
  zolder: 50,
  brands_hatch: 50,
  silverstone: 60,
  paul_ricard: 80,
  misano: 50,
  spa: 82,
  nurburgring: 50,
  barcelona: 50,
  hungaroring: 50,
  zandvoort: 50,
  kyalami: 50,
  mount_panorama: 50,
  suzuka: 105,
  laguna_seca: 50,
  imola: 50,
  oulton_park: 50,
  donington: 50,
  snetterton: 50,
  cota: 70,
  indianapolis: 60,
  watkins_glen: 60,
  valencia: 50,
  nurburgring_24h: 110,
}
export function capacity(c: AllConfigs) {
  return Object.prototype.hasOwnProperty.call(slots, c.event.track) ? slots[c.event.track] : undefined
}
export function connections(c: AllConfigs) {
  const teams = c.entryList.entries
  return (
    Math.max(teams.length, Math.min(capacity(c) ?? Infinity, c.settings.maxCarSlots)) +
    teams.reduce((n, e) => n + Math.max(0, e.drivers.length - 1), 0)
  )
}
export function combinedBop(entry: Entry, bop: BopEntry) {
  return `${(entry.ballastKg || 0) + (bop.ballastKg || 0)} kg · ${(entry.restrictor || 0) + (bop.restrictor || 0)}%`
}
export const validNumber = (n: number) => n === -1 || integer(n, 1, 998)
const integer = (v: number, min = 0, max = Infinity) => Number.isSafeInteger(v) && v >= min && v <= max
const flag = (v: number) => v === 0 || v === 1
const obj = (v: unknown) => v && typeof v === 'object' && !Array.isArray(v)
const invalid = (key: string) => {
  throw Error(tr('配置结构无效，请检查 ', 'Invalid configuration structure in ') + key)
}
export function normalizeList(raw: EntryList): EntryList {
  if (!obj(raw) || !Array.isArray(raw.entries)) invalid('entrylist.json')
  const entries = raw.entries.map((e, i) => {
    if (!obj(e) || !Array.isArray(e.drivers) || (e.teamName != null && typeof e.teamName !== 'string'))
      invalid('entries[' + i + ']')
    const drivers = e.drivers.map((d) => {
      if (
        !obj(d) ||
        [d.playerID, d.firstName, d.lastName, d.shortName].some((v) => v != null && typeof v !== 'string')
      )
        invalid('drivers')
      const id = d.playerID?.trim() ?? ''
      return {
        ...d,
        firstName: d.firstName ?? '',
        lastName: d.lastName ?? '',
        shortName: d.shortName ?? '',
        playerID: /^s?\d{17}$/i.test(id) ? 'S' + id.slice(-17) : id,
      }
    })
    return {
      ...e,
      teamName: e.teamName ?? '',
      raceNumber: e.raceNumber ?? -1,
      defaultGridPosition: e.defaultGridPosition ?? -1,
      ballastKg: e.ballastKg ?? 0,
      restrictor: e.restrictor ?? 0,
      forcedCarModel: e.forcedCarModel ?? -1,
      isServerAdmin: e.isServerAdmin ?? 0,
      overrideDriverInfo: e.overrideDriverInfo ?? 0,
      overrideCarModelForCustomCar: e.overrideCarModelForCustomCar ?? 1,
      customCar: e.customCar ?? '',
      drivers,
    }
  })
  return { ...raw, entries, forceEntryList: raw.forceEntryList ?? 0 }
}
function cleanTrack(value: string) {
  if (typeof value !== 'string') return invalid('track')
  const base = value.replace(/_20(19|20|21)$/, '')
  return TRACKS.includes(base) ? base : value
}
export function defaults(): AllConfigs {
  return {
    settings: defaultSettings(),
    configuration: defaultConfiguration(),
    event: defaultEvent(),
    eventRules: defaultEventRules(),
    assistRules: defaultAssistRules(),
    entryList: defaultEntryList(),
    bop: defaultBop(),
  }
}
export function loadConfig(input: Partial<AllConfigs>) {
  if (!obj(input)) invalid('JSON')
  const c = defaults()
  const missing: string[] = []
  for (const key of Object.keys(c) as Tab[]) {
    const source = input[key]
    if (source === undefined) {
      missing.push(key)
      continue
    }
    if (!obj(source)) invalid(key)
    const absent = Object.keys(c[key]).filter((k) => !Object.hasOwnProperty.call(source, k))
    if (absent.length) missing.push(key + ' (' + absent.join(', ') + ')')
    const target = c[key] as unknown as Record<string, unknown>
    for (const [name, value] of Object.entries(source)) {
      if (['__proto__', 'constructor', 'prototype'].includes(name)) invalid(key + '.' + name)
      if (key === 'settings' && name === 'adminPassword' && value === null) continue
      if (
        (typeof target[name] === 'string' ||
          (key === 'configuration' && name === 'publicIP') ||
          (key === 'event' && name === 'metaData')) &&
        typeof value !== 'string'
      )
        invalid(key + '.' + name)
      if (typeof target[name] === 'number' && typeof value === 'object' && value !== null)
        invalid(key + '.' + name)
      target[name] = value
    }
  }
  c.entryList = normalizeList(c.entryList)
  c.eventRules = normalizeRules(c.eventRules)
  if (!Array.isArray(c.event.sessions) || !c.event.sessions.every(obj)) invalid('sessions')
  if (!Array.isArray(c.bop.entries) || !c.bop.entries.every(obj)) invalid('bop')
  c.event.sessions = c.event.sessions.map((s) => ({ ...s }))
  const migrations = new Set<string>()
  function trackName(original: string) {
    const track = cleanTrack(original)
    if (track !== original) migrations.add(original + ' → ' + track)
    return track
  }
  c.event.track = trackName(c.event.track)
  c.bop.entries = c.bop.entries.map((b) => ({
    ballastKg: 0,
    restrictor: 0,
    ...(b as Partial<BopEntry>),
    track: trackName(b.track),
    carModel: b.carModel,
  }))
  return { configs: c, missing, migrations: [...migrations] }
}
export function entryIssues(list: EntryList, c?: AllConfigs) {
  const issues: Issue[] = []
  const ids = new Map<string, number>(),
    numbers = new Set<number>(),
    grids = new Set<number>()
  const limit = c && capacity(c)
  const qualified = c?.event.sessions.some(
    (s, i, all) => s.sessionType === 'R' && all.slice(0, i).some((q) => q.sessionType === 'Q'),
  )
  if (!flag(list.forceEntryList))
    issues.push({ tab: 'entryList', message: 'forceEntryList ∈ {0, 1}', warning: false })
  if (list.forceEntryList && !list.entries.length)
    issues.push({
      tab: 'entryList',
      message: tr('强制名单为空，请添加车手或关闭强制名单。', 'Add drivers or turn off forced entry list.'),
      warning: false,
    })
  list.entries.forEach((e, i) => {
    const add = (msg: string, warning = false) =>
      issues.push({
        tab: 'entryList',
        warning,
        message: `${i + 1} · ${e.teamName || '#' + e.raceNumber} · ${msg}`,
      })
    if (!validNumber(e.raceNumber)) add(tr('车号应为 -1 或 1–998', 'Race number must be -1 or 1–998'))
    if (e.raceNumber > 0 && numbers.has(e.raceNumber)) add(tr('指定车号重复', 'Duplicate race number'), true)
    numbers.add(e.raceNumber)
    if (!Number.isSafeInteger(e.defaultGridPosition)) add(tr('发车位须为整数', 'Use a whole grid position'))
    if (e.defaultGridPosition > 0) {
      if (qualified) add(tr('排位后的正赛会忽略指定发车位', 'Grid ignored for races after qualifying'), true)
      if (grids.has(e.defaultGridPosition) || (limit && e.defaultGridPosition > limit))
        add(tr('发车位重复或超出赛道容量', 'Grid position duplicated or above track capacity'), true)
      grids.add(e.defaultGridPosition)
    }
    if (!(Number.isFinite(e.ballastKg) && e.ballastKg >= 0 && e.ballastKg <= 100))
      add(tr('配重范围 0–100 kg', 'Ballast must be 0–100 kg'))
    if (!(Number.isFinite(e.restrictor) && e.restrictor >= 0 && e.restrictor <= 20))
      add(tr('进气限制范围 0–20%', 'Restrictor must be 0–20%'))
    if (![e.isServerAdmin, e.overrideDriverInfo, e.overrideCarModelForCustomCar].every(flag))
      add(tr('车队开关只接受 0 或 1', 'Team flags must be 0 or 1'))
    if (typeof e.customCar !== 'string') add('customCar · ' + tr('请输入文件名', 'Enter a filename'))
    const group = getCarClass(e.forcedCarModel)
    if (!integer(e.forcedCarModel, -1)) add(tr('车型编号无效', 'Invalid car ID'))
    else if (
      e.forcedCarModel !== -1 &&
      (group === 'unknown' || (c && c.settings.carGroup !== 'FreeForAll' && group !== c.settings.carGroup))
    )
      add(tr('请核对强制车型与车辆组', 'Check forced car and class'), true)
    if (!e.drivers.length) add(tr('至少添加一名车手', 'Add at least one driver'))
    if (c && e.drivers.length > c.eventRules.maxDriversCount)
      add(tr('人数超过规则设置，请核对每车人数', 'Team exceeds the configured crew size'), true)
    e.drivers.forEach((d, j) => {
      const driver = tr('车手 ', 'Driver ') + (j + 1) + ' · '
      if (!/^S\d{17}$/.test(d.playerID))
        add(driver + tr('缺少有效 Steam64 ID', 'Missing or invalid Steam64 ID'))
      else if (ids.has(d.playerID))
        add(driver + tr('Steam ID 重复，另见条目 ', 'Duplicate Steam ID in entry ') + ids.get(d.playerID))
      else ids.set(d.playerID, i + 1)
      if (d.driverCategory !== undefined && !integer(d.driverCategory, 0, 3))
        add(driver + tr('车手等级应为 0–3', 'Use category 0–3'))
      if (e.overrideDriverInfo && !d.lastName?.trim())
        add(driver + tr('覆盖资料时请核对姓名', 'Check name before overriding driver info'), true)
    })
  })
  return issues
}

export function inspect(c: AllConfigs) {
  const { configuration: n, settings: s, event: e, eventRules: r, entryList: list, assistRules: a } = c
  const issues: Issue[] = []
  const add = (tab: Tab, message: string, warning = false, field?: string) =>
    issues.push({ tab, message, warning, field })
  const pub = isPublic(c),
    cap = capacity(c)
  const base = defaults()
  for (const tab of Object.keys(base) as Tab[]) {
    for (const [key, value] of Object.entries(base[tab])) {
      const actual = (c[tab] as unknown as Record<string, unknown>)[key]
      if (typeof actual !== typeof value || (typeof value === 'number' && !Number.isFinite(actual)))
        add(tab, key + tr(' · 字段类型错误或未填写', ' · Missing value or incorrect type'), false, key)
    }
  }
  for (const key of ['udpPort', 'tcpPort'] as const)
    if (!integer(n[key], 1, 65535)) add('configuration', key + ' · 1–65535', false, key)
  if (!integer(n.maxConnections, 1))
    add(
      'configuration',
      tr('最大连接数应为正整数', 'Enter a positive whole connection count'),
      false,
      'maxConnections',
    )
  else if (n.maxConnections < connections(c))
    add(
      'configuration',
      tr(
        '计划车位及换人至少需要以下连接数，观众另计',
        'Planned cars and team members need at least this many connections, plus spectators',
      ) +
        ' · ' +
        connections(c),
      true,
      'maxConnections',
    )
  if (n.publicIP)
    add(
      'configuration',
      tr(
        '指定公网 IP 需要额外握手，失败将导致服务器退出。',
        'A public IP override requires an extra handshake. Failure stops the server.',
      ),
      true,
      'publicIP',
    )
  if (!flag(n.lanDiscovery) || !flag(n.registerToLobby))
    add('configuration', tr('网络开关只接受 0 或 1', 'Network flags must be 0 or 1'))
  for (const key of ['safetyRatingRequirement', 'racecraftRatingRequirement'] as const)
    if (!integer(s[key], -1, 99))
      add(
        'settings',
        (key === 'safetyRatingRequirement' ? 'SA' : 'RC') +
          ' · ' +
          tr('请输入 -1 或 0–99 的整数', 'Enter -1 or an integer from 0 to 99'),
        false,
        key,
      )
  if (!integer(s.trackMedalsRequirement, 0, 3))
    add('settings', tr('赛道奖牌应为 0–3', 'Track medals must be 0–3'))
  if (!CAR_GROUPS.includes(s.carGroup))
    add('settings', tr('请核对未识别的车辆组', 'Check unrecognized car group'), true)
  if (s.password && s.password === s.spectatorPassword)
    add(
      'settings',
      tr('观众密码和入场密码不能相同', 'Spectator and join passwords must differ'),
      false,
      'spectatorPassword',
    )
  if (!integer(s.maxCarSlots, 1))
    add('settings', tr('最大车辆数应为正整数', 'Enter a positive whole car count'), false, 'maxCarSlots')
  else if (cap && s.maxCarSlots > cap)
    add(
      'settings',
      tr('赛道最大车位 ', 'Maximum track slots ') + cap,
      true,
      'maxCarSlots',
    )
  if (s.centralEntryListPath)
    add(
      'settings',
      tr(
        'Agent 不支持外部名单路径，请清空后部署',
        'Clear the external entry list path before Agent deployment',
      ),
    )
  if (![0, 1, 3].includes(s.formationLapType))
    add('settings', tr('编队圈类型应为 0、1 或 3', 'Formation type must be 0, 1 or 3'))
  if (pub && (!s.shortFormationLap || s.formationLapType === 1))
    add('settings', tr('长编队圈和自由编队仅限私服', 'Long and free formation laps require a private server'))
  if (!integer(e.preRaceWaitingTimeSeconds, 30))
    add(
      'event',
      tr('赛前等待至少 30 秒', 'Pre-race wait must be at least 30 seconds'),
      false,
      'preRaceWaitingTimeSeconds',
    )
  for (const key of ['postQualySeconds', 'postRaceSeconds'] as const)
    if (!integer(e[key]))
      add('event', key + tr(' · 请填写非负整数秒', ' · Enter non-negative whole seconds'), false, key)
  if (e.postQualySeconds === 0)
    add(
      'event',
      tr('排位后等待为 0 可能影响发车位生成', 'Zero post-qualifying wait can disrupt grid formation'),
      true,
      'postQualySeconds',
    )
  if (!TRACKS.includes(e.track))
    add('event', tr('手册未列出该赛道，请核对名称', 'Unrecognized track, check the track key'), true)
  if (!integer(e.weatherRandomness, 0, 7))
    add('event', tr('天气随机性应为 0–7 的整数', 'Weather randomness must be an integer from 0 to 7'))
  for (const key of ['cloudLevel', 'rain'] as const)
    if (!integer(e[key] * 10, 0, 10)) add('event', key + ' · 0–1 (0.1)')
  if (e.isFixedConditionQualification && e.weatherRandomness !== 0)
    add('event', tr('固定排位条件要求天气随机性为 0', 'Fixed qualifying requires weather randomness of 0'))
  e.sessions.forEach((x, i) => {
    const name = tr('第 ' + (i + 1) + ' 节', 'Session ' + (i + 1)) + ' · '
    if (
      !integer(x.dayOfWeekend, 1, 3) ||
      !integer(x.hourOfDay, 0, 23) ||
      !['P', 'Q', 'R'].includes(x.sessionType)
    )
      add('event', name + tr('请核对比赛日、小时和阶段类型', 'Check day, hour and session type'))
    if (!integer(x.timeMultiplier, 0, 24))
      add(
        'event',
        name + tr('时间倍率应为 0–24 的整数', 'Time multiplier must be an integer from 0 to 24'),
        false,
        'multiplier-' + i,
      )
    if (i > 0 && x.dayOfWeekend < e.sessions[i-1].dayOfWeekend)
      add('event',name + tr('比赛日早于上一节，请核对星期设置','Session day is earlier than the previous day'),true)
  })
  if (['spa', 'silverstone', 'nurburgring_24h'].includes(e.track) && e.sessionOverTimeSeconds <= 120)
    add(
      'event',
      tr(
        '长赛道建议按预计圈速的 107% 设置延长时间',
        'For long tracks consider overtime of 107% of a typical lap',
      ),
      true,
      'sessionOverTimeSeconds',
    )
  if (
    !Number.isFinite(a.stabilityControlLevelMax) ||
    a.stabilityControlLevelMax < 0 ||
    a.stabilityControlLevelMax > 100
  )
    add('assistRules', tr('稳定控制范围 0–100%', 'Stability control must be 0–100%'))
  for (const tab of ['settings', 'event', 'assistRules'] as const) {
    for (const [key, value] of Object.entries(c[tab])) {
      if (
        Object.hasOwnProperty.call(base[tab], key) &&
        /^(disable|isRaceLocked|shortFormationLap|dumpLeaderboards|dumpEntryList|randomizeTrackWhenEmpty|allowAutoDQ|ignorePrematureDisconnects|isFixedConditionQualification|simracerWeatherConditions)/.test(
          key,
        ) &&
        !flag(value)
      )
        add(tab, key + ' ∈ {0, 1}')
    }
  }
  if (pub) {
    if (list.forceEntryList)
      add(
        'entryList',
        tr('公开服不能强制名单，请关闭或切换私服', 'Turn off forced entry list or use a private server'),
      )
    if (Object.entries(a).some(([k, v]) => v !== base.assistRules[k as keyof typeof a]))
      add(
        'assistRules',
        tr('公开服允许所有辅助，限制将被忽略', 'Public servers ignore assist restrictions'),
        true,
      )
    if (Object.entries(r).some(([k, v]) => v !== base.eventRules[k as keyof typeof r]))
      add('eventRules', tr('公开服会忽略自定义赛事规则', 'Public servers ignore custom event rules'), true)
  }
  const solo = list.entries.filter((x) => x.drivers.length === 1).length
  if (solo && r.isMandatoryPitstopSwapDriverRequired)
    add(
      'eventRules',
      tr('以下数量的单人车队将跳过强制换人', 'Single-driver entries exempt from mandatory swaps') +
        ' · ' +
        solo,
      true,
      'crew',
    )
  if (r.maxTotalDrivingTime > 0 && list.entries.some((x) => x.drivers.length < r.maxDriversCount))
    add(
      'eventRules',
      tr(
        '未满编车队的个人总时长会由 ACC 补偿，预算按满编估算',
        'ACC compensates smaller crews. Estimates assume full teams.',
      ),
      true,
      'crew',
    )
  if (list.entries.length > Math.min(cap ?? Infinity, s.maxCarSlots))
    add('entryList', tr('登记车辆超过计划车位', 'Registered cars exceed planned slots'), true)
  issues.push(...entryIssues(list, c))
  const keys = new Set<string>()
  for (const b of c.bop.entries) {
    const key = b.track + ' #' + b.carModel
    if (keys.has(key)) add('bop', key + tr(' · 重复条目', ' · Duplicate entry'))
    keys.add(key)
    if (!b.track || !integer(b.carModel) || !Number.isFinite(b.ballastKg) || !Number.isFinite(b.restrictor))
      add('bop', key + tr(' · 数据不完整', ' · Invalid BoP data'))
    else if (!TRACKS.includes(b.track) || getCarClass(b.carModel) === 'unknown')
      add('bop', key + tr(' · 请核对赛道和车型', ' · Check track and car'), true)
  }
  const race = checkRaceRules({ event: e, eventRules: r })
  race.errors.forEach((msg, i) => add(i < race.eventErrors ? 'event' : 'eventRules', msg))
  race.warnings.forEach((msg) => add('eventRules', msg, true))
  const errors = issues.filter((i) => !i.warning)
  return {
    issues,
    errors: errors.map((i) => i.message),
    warnings: issues.filter((i) => i.warning).map((i) => i.message),
    fixTab: errors[0]?.tab ?? 'event',
  }
}
