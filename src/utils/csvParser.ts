import { tr } from '../i18n'
import { carModelTranslations, driverCategoryTranslations } from '../i18n/mappings'
import type { EntryList, Entry } from '../types/configuration'
import { entryIssues } from './configCheck'

const fields = [
  'playerID',
  'teamName',
  'raceNumber',
  'defaultGridPosition',
  'firstName',
  'lastName',
  'shortName',
  'overrideDriverInfo',
  'isServerAdmin',
  'nationality',
  'driverCategory',
  'forcedCarModel',
  'ballastKg',
  'restrictor',
]
export const csvTemplate = fields.join(',') + '\r\n'
const quote = (value: unknown) => '"' + String(value ?? '').replace(/"/g, '""') + '"'
export function encodeCSV(list: EntryList) {
  return (
    csvTemplate +
    list.entries
      .flatMap((e) =>
        e.drivers.map((d) =>
          [
            d.playerID,
            e.teamName,
            e.raceNumber ?? -1,
            e.defaultGridPosition ?? -1,
            d.firstName,
            d.lastName,
            d.shortName,
            e.overrideDriverInfo ?? 0,
            e.isServerAdmin ?? 0,
            d.nationality,
            d.driverCategory,
            e.forcedCarModel ?? -1,
            e.ballastKg ?? 0,
            e.restrictor ?? 0,
          ]
            .map(quote)
            .join(','),
        ),
      )
      .join('\r\n')
  )
}

function rows(text: string) {
  const data: string[][] = []
  let quoted = false,
    row: string[] = [],
    cell = ''
  const delimiter = text.split('\n', 1)[0].includes('\t') ? '\t' : ','
  for (let i = 0; i <= text.length; i++) {
    const ch = text[i] ?? '\n'
    if (ch === '"') {
      if (quoted && text[i + 1] === '"') {
        cell += '"'
        i++
      } else quoted = !quoted
    } else if (!quoted && (ch === delimiter || ch === '\n')) {
      row.push(cell.trim())
      cell = ''
      if (ch === '\n') {
        data.push(row)
        row = []
      }
    } else if (ch !== '\r') cell += ch
  }
  if (quoted) throw Error(tr('引号未闭合', 'Unclosed quotation mark'))
  return data
}
const key = (s: string) => s.toLowerCase().replace(/[\s-]/g, '')
function names(map: typeof carModelTranslations) {
  const out = new Map<string, number>()
  for (const [id, pair] of Object.entries(map))
    for (const label of [pair.zh, pair.en]) out.set(key(label), Number(id))
  return out
}
const cars = names(carModelTranslations),
  levels = names(driverCategoryTranslations)
levels.set('铂金', 3)
for (const [id, alias] of [
  [31, '奥迪 R8 LMS EVO II'],
  [22, '迈凯伦 720S GT3'],
  [23, '保时捷911 GT3 R (2019)'],
  [20, '阿斯顿马丁 V8 Vantage GT3'],
  [16, '兰博基尼 Huracan GT3 EVO'],
  [1, '奔驰AMG GT3'],
  [2, '法拉利 488 GT3 2018'],
] as const)
  cars.set(key(alias), id)

export function parseCSV(content: string) {
  const errors: string[] = [],
    warnings: string[] = []
  const entries: Entry[] = [],
    teams = new Map<string, Entry>()
  const entryList = { entries, forceEntryList: 0 }
  const lines = rows(content.replace(/^\uFEFF/, ''))
  let columns = fields,
    first = true
  for (const [i, row] of lines.entries()) {
    if (row.length === 1 && !row[0]) continue
    const prefix = tr('第 ' + (i + 1) + ' 行', 'Row ' + (i + 1)) + ' · '
    if (first) {
      first = false
      const headers = row.map((s) => s.split('(')[0].trim().toLowerCase())
      if (headers.includes('playerid') || headers.includes('racenumber')) {
        columns = headers.map((name) => fields.find((f) => f.toLowerCase() === name) ?? '')
        if (
          columns.includes('') ||
          new Set(columns).size !== columns.length ||
          !fields.slice(0, 13).every((f) => columns.includes(f))
        ) {
          errors.push(
            prefix + tr('表头不符合模板，请下载 14 列模板', 'Invalid header. Download the 14-column template.'),
          )
          break
        }
        continue
      }
    }
    if (row.length !== columns.length && !(columns === fields && row.length === 13)) {
      errors.push(prefix + tr('列数不匹配，请使用标准模板', 'Column count mismatch. Use the CSV template.'))
      continue
    }
    const r: Record<string, string> = Object.fromEntries(columns.map((f, j) => [f, row[j] ?? '']))
    function number(field: string, fallback: number, map?: Map<string, number>) {
      const raw = r[field]
      if (!raw) return fallback
      const value = map?.get(key(raw)) ?? (/^-?\d+(\.\d+)?$/.test(raw) ? Number(raw) : NaN)
      if (!Number.isFinite(value)) throw Error(field + ' · ' + tr('无法识别', 'Unrecognized value'))
      return value
    }
    try {
      if (!/^s?\d{17}$/i.test(r.playerID)) throw Error(tr('请填写有效 Steam64 ID', 'Enter a valid Steam64 ID'))
      const driver = {
        playerID: 'S' + r.playerID.slice(-17),
        firstName: r.firstName,
        lastName: r.lastName,
        shortName: r.shortName,
        driverCategory: number('driverCategory', 0, levels),
        nationality: number('nationality', 0),
      }
      const e: Entry = {
        teamName: r.teamName,
        raceNumber: number('raceNumber', -1),
        defaultGridPosition: number('defaultGridPosition', -1),
        overrideDriverInfo: number('overrideDriverInfo', 0),
        isServerAdmin: number('isServerAdmin', 0),
        forcedCarModel: number('forcedCarModel', -1, cars),
        ballastKg: number('ballastKg', 0),
        restrictor: number('restrictor', 0),
        customCar: '',
        overrideCarModelForCustomCar: 1,
        drivers: [driver],
      }
      const bad = entryIssues({ entries: [e], forceEntryList: 0 }).find((x) => !x.warning)
      if (bad) throw Error(bad.message)
      const teamKey = JSON.stringify([e.teamName, e.raceNumber, !e.teamName && e.raceNumber === -1 ? i : null])
      const existing = teams.get(teamKey)
      if (existing) {
        if (JSON.stringify({ ...existing, drivers: [] }) !== JSON.stringify({ ...e, drivers: [] }))
          throw Error(tr('同车数据冲突，请核对车号及车辆设置', 'Conflicting settings for the same car'))
        existing.drivers.push(driver)
      } else {
        if (e.teamName && entries.some((x) => x.teamName === e.teamName))
          warnings.push(prefix + tr('同名不同车号，已分车', 'Same team with different numbers, kept separate'))
        teams.set(teamKey, e)
        entries.push(e)
      }
    } catch (err) {
      errors.push(prefix + (err as Error).message)
    }
  }
  if (!entries.length && !errors.length)
    errors.push(tr('没有有效车手，保留现有名单', 'No valid drivers. Current list preserved.'))
  for (const issue of entryIssues(entryList)) (issue.warning ? warnings : errors).push(issue.message)
  return { success: errors.length === 0, entryList, errors, warnings }
}
