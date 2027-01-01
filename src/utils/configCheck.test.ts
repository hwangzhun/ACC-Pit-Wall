import { describe, it, expect } from 'vitest'
import { defaults, inspect, capacity, loadConfig, normalizeList, entryIssues, connections } from './configCheck'
import { parseCSV, csvTemplate, encodeCSV } from './csvParser'
import { requireValidSteamIdForDriver } from './steamId'
import { serverJson } from './configManager'
import { transformTauriBopData } from '../services/lfmApi'
import { getCarClass } from '../components/bop/utils'
import type { EntryList } from '../types/configuration'

function config() {
  const c = defaults()
  c.event.sessions.push({
    sessionType: 'P',
    hourOfDay: 12,
    dayOfWeekend: 2,
    timeMultiplier: 0,
    sessionDurationMinutes: 20,
  })
  return c
}
const row = 'S76561100000000001,Test,23,1,A,One,ONE,1,0,0,Bronze,宝马 M4 GT3,100,20'
describe('Server Admin Handbook 1.10.2', () => {
  it('allows repeated starts and overlapping simulated hours while flagging reversed days',()=>{
    const c=config()
    const s=c.event.sessions[0]
    c.event.sessions=[{...s,timeMultiplier:24},{...s,sessionType:'Q'},{...s,sessionType:'R',hourOfDay:s.hourOfDay+1}]
    expect(inspect(c).warnings).toEqual([])
    c.event.sessions[2].dayOfWeekend=1
    expect(inspect(c).warnings).toHaveLength(1)
  })
  it('accepts equal ports and a frozen clock, rejects out of range settings', () => {
    const c = config()
    c.configuration.tcpPort = c.configuration.udpPort
    c.event.ambientTemp = -2
    c.settings.safetyRatingRequirement = 99
    c.event.preRaceWaitingTimeSeconds = 30
    expect(inspect(c).errors).toEqual([])
    c.event.preRaceWaitingTimeSeconds = 10
    c.settings.safetyRatingRequirement = 100
    c.settings.racecraftRatingRequirement = -3
    c.configuration.maxConnections = -1
    c.settings.password = c.settings.spectatorPassword = 'test'
    c.event.sessions[0].timeMultiplier = 28
    c.event.postRaceSeconds = -1
    c.event.isFixedConditionQualification = 1
    expect(inspect(c).errors).toHaveLength(8)
  })
  it('uses the track maximum regardless of lobby registration or password', () => {
    const c = config()
    expect(capacity(c)).toBe(60)
    c.settings.maxCarSlots = 60
    expect(connections(c)).toBe(60)
    expect(inspect(c).issues.some(w => w.field === 'maxCarSlots')).toBe(false)
    c.event.track = 'suzuka'
    expect(capacity(c)).toBe(105)
    c.event.track = 'monza'
    c.settings.password = 'test'
    expect(capacity(c)).toBe(60)
    c.settings.password = ''
    c.configuration.registerToLobby = 0
    c.event.track = 'nurburgring_24h'
    expect(capacity(c)).toBe(110)
    c.event.track = 'red_bull_ring'
    expect(capacity(c)).toBeUndefined()
    c.bop.entries = [{ track: 'monza', carModel: 30, ballastKg: -48, restrictor: 0 }]
    expect(inspect(c).errors).toEqual([])
  })
  it('reports ignored settings, exempts ordinary lists and catches empty forced lists', () => {
    const c = config()
    c.assistRules.disableAutoGear = 1
    c.eventRules.isRefuellingAllowedInRace = false
    expect(inspect(c).warnings).toHaveLength(2)
    c.entryList.forceEntryList = 1
    expect(inspect(c).errors).toHaveLength(2)
    c.settings.password = 'test'
    expect(inspect(c).errors).toHaveLength(1)
    expect(inspect(c).warnings).toHaveLength(0)
  })
  it('never carries local settings into a partial pull and preserves explicit zeros', () => {
    const old = config()
    old.settings.password = 'test'
    old.entryList = parseCSV(row).entryList
    const { configs: c, missing } = loadConfig({
      settings: { ...defaults().settings, ignorePrematureDisconnects: 0 },
      event: { ...old.event, track: 'spa_2019' },
    })
    expect(c.settings.ignorePrematureDisconnects).toBe(0)
    expect(c.settings.password).toBe('')
    expect(c.entryList.entries).toEqual([])
    expect(c.event.track).toBe('spa')
    expect(missing).toContain('entryList')
    expect(defaults().settings.ignorePrematureDisconnects).toBe(1)
  })
  it('rejects malformed text and collection fields without mutating the source', () => {
    const c = config()
    expect(() => loadConfig(JSON.parse('{"settings":{"password":[]}}'))).toThrow(/settings.password/)
    expect(() => loadConfig(JSON.parse('{"event":{"sessions":[null]}}'))).toThrow(/sessions/)
    expect(loadConfig(JSON.parse('{"settings":{"adminPassword":null}}')).configs.settings.adminPassword).toBe(
      '',
    )
    expect(loadConfig(c).configs).toEqual(c)
  })
  it('does not turn invalid letters in IDs into different player records', () => {
    expect(requireValidSteamIdForDriver('S7656110000A0000001').ok).toBe(false)
    expect(requireValidSteamIdForDriver('s76561100000000001')).toEqual({
      ok: true,
      normalized: 'S76561100000000001',
    })
  })
  it('writes a UTF-16LE BOM and preserves Chinese and supplementary characters', () => {
    const data = { serverName: '蒙扎 🏁' }
    const buffer = serverJson(data)
    expect([...new Uint8Array(buffer, 0, 2)]).toEqual([255, 254])
    expect(JSON.parse(new TextDecoder('utf-16le').decode(buffer))).toEqual(data)
  })
  it('reports track migrations and skipped LFM rows without substituting car zero', () => {
    const c = config()
    c.event.track = 'monza_2021'
    expect(loadConfig(c).migrations).toEqual(['monza_2021 → monza'])
    const result = transformTauriBopData([
      {
        track: 'monza',
        bop: {
          GT3: [{}, { car_model: 0, ballast: -51 }, { car_model: 2, restrictor: 'bad' }],
          TCX: [{ car_model: 27 }],
        },
      },
    ])
    expect(result.skipped).toBe(2)
    expect(result.data.map((x) => x.carModel)).toEqual([0, 27])
    expect(result.data[0].ballastKg).toBe(-51)
  })
  it('classifies Cup, TCX and GT models by ID', () => {
    expect([9, 18, 26, 27, 28, 29, 30, 54, 56, 81, 82].map(getCarClass)).toEqual([
      'GTC',
      'GTC',
      'GTC',
      'TCX',
      'GTC',
      'GTC',
      'GT3',
      'unknown',
      'GT4',
      'unknown',
      'GT2',
    ])
  })
})
describe('Entry list import and export', () => {
  it('accepts minimal entries and multiple automatic numbers', () => {
    const list = normalizeList({
      entries: [1, 2].map((i) => ({ drivers: [{ playerID: '7656110000000000' + i }] })),
    } as EntryList)
    expect(entryIssues(list)).toEqual([])
    expect(list.entries[0]).toMatchObject({
      raceNumber: -1,
      overrideCarModelForCustomCar: 1,
      drivers: [{ playerID: 'S76561100000000001' }],
    })
    expect(parseCSV(encodeCSV(list)).entryList.entries).toHaveLength(2)
  })
  it('skips headers and round-trips quoted text without changing IDs', () => {
    const list = parseCSV('\uFEFF' + csvTemplate + row.replace('Test', '"A, ""B"""')).entryList
    expect(list.entries).toHaveLength(1)
    expect(list.entries[0]).toMatchObject({
      teamName: 'A, "B"',
      forcedCarModel: 30,
      drivers: [{ driverCategory: 0 }],
    })
    expect(parseCSV(encodeCSV(list)).entryList).toEqual(list)
    expect(parseCSV(row.replace('宝马', 'BMW')).entryList.entries[0].forcedCarModel).toBe(30)
  })
  it.each([
    '',
    '1,2,3,4,5',
    csvTemplate,
    row.slice(18),
    row.replace('Bronze', 'Elite'),
    row.replace('23,', '999,'),
    row.replace('23,', '0,'),
    row.replace('23,', '2.9,'),
    row.replace('100,20', '101,20'),
    row.replace('100,20', '100,21'),
    row.replace('宝马 M4 GT3', 'bad'),
    row + '\n' + row,
  ])('rejects invalid or empty input %#', (input) => {
    expect(parseCSV(input).success).toBe(false)
  })
  it('accounts for co-drivers and does not combine cars with different numbers', () => {
    const second = row.replace('001,', '002,')
    const c = config()
    c.entryList = parseCSV(row + '\n' + second).entryList
    expect(connections(c)).toBe(21)
    expect(parseCSV(row + '\n' + second.replace(',23,', ',24,')).entryList.entries).toHaveLength(2)
  })
})
