import { describe, expect, it } from 'vitest'
import type { EventRules, Session } from '../types/configuration'
import { defaultEvent, defaultEventRules } from '../types/defaults'
import { checkRaceRules, normalizeRules } from './raceRules'

function session(sessionType: Session['sessionType'], sessionDurationMinutes: number): Session {
  return { sessionType, sessionDurationMinutes, dayOfWeekend: 2, hourOfDay: 14, timeMultiplier: 6 }
}
function check(rules: Partial<EventRules> = {}, races = [180], overtime = 120) {
  return checkRaceRules({
    event: {
      ...defaultEvent(),
      sessionOverTimeSeconds: overtime,
      sessions: [session('Q', 20), ...races.map((minutes) => session('R', minutes))],
    },
    eventRules: { ...defaultEventRules(), ...rules },
  })
}
const endurance = {
  driverStintTimeSec: 3900,
  maxTotalDrivingTime: 3900,
  maxDriversCount: 3,
  mandatoryPitstopCount: 2,
}

describe('ACC event rules', () => {
  it('converts legacy off values and fastest lap to the handbook representation', () => {
    expect(
      normalizeRules({
        qualifyStandingType: 0,
        pitWindowLengthSec: 0,
        driverStintTimeSec: 0,
        maxTotalDrivingTime: 0,
      }),
    ).toEqual(defaultEventRules())
    expect(check().errors).toEqual([])
  })
  it.each([
    'mandatoryPitstopCount',
    'tyreSetCount',
    'maxDriversCount',
    'driverStintTimeSec',
    'maxTotalDrivingTime',
    'pitWindowLengthSec',
  ] as const)('blocks an invalid imported %s', (key) => {
    expect(check(normalizeRules({ [key]: -9 })).fields[key]).toBeTruthy()
    expect(check({ [key]: 1.1 }).fields[key]).toBeTruthy()
  })
  it('checks each race separately, without qualifying or clock multiplier', () => {
    const result = check(endurance, [180, 60])
    expect(result.errors).toEqual([])
    expect(result.warnings).toEqual([])
    expect(result.plans.map((p) => p.seconds)).toEqual([10800, 3600])
    expect(result.plans[0]).toMatchObject({ budget: 10920, perDriver: 3640 })
  })
  it('rejects a window outside a single-stop format or longer than any race', () => {
    expect(check({ pitWindowLengthSec: 600 }).errors.length).toBe(1)
    expect(check({ mandatoryPitstopCount: 1, pitWindowLengthSec: 600 }, [60, 9]).errors.length).toBe(1)
    expect(check({ mandatoryPitstopCount: 1, pitWindowLengthSec: 600 }, [60, 10]).errors).toEqual([])
  })
  it('rejects missing limits but warns on estimated crew shortages', () => {
    expect(check({ driverStintTimeSec: 300 }).fields.maxTotalDrivingTime).toBeTruthy()
    expect(check({ maxTotalDrivingTime: 600 }).fields.driverStintTimeSec).toBeTruthy()
    expect(check({ ...endurance, maxTotalDrivingTime: 3599 }).warnings).toHaveLength(2)
    expect(check({ ...endurance, maxDriversCount: 2 }).warnings).toHaveLength(1)
  })
  it('keeps driving budgets independent of mandatory stops and natural pit entries', () => {
    const snapshot = { driverStintTimeSec: 600, maxTotalDrivingTime: 3900 }
    const baseline = check(snapshot, [60])
    expect(baseline.warnings).toEqual([])
    for (const mandatoryPitstopCount of [0, 1, 5, 9]) {
      const result = check({ ...snapshot, mandatoryPitstopCount }, [60])
      expect(result.errors).toEqual([])
      expect(result.warnings).toEqual([])
      expect(result.plans).toEqual(baseline.plans)
    }
    expect(
      check({ ...endurance, driverStintTimeSec: 3600, maxTotalDrivingTime: 3600 }, [180], 0).warnings,
    ).toEqual([])
  })
  it('allows practice-only schedules and rejects invalid timing or a missing non-race session', () => {
    expect(check({}, []).errors).toEqual([])
    expect(check({}, [0]).errors.length).toBe(1)
    expect(check({}, [10], -1).errors.length).toBe(1)
    expect(checkRaceRules({ event: defaultEvent(), eventRules: defaultEventRules() }).errors).toHaveLength(1)
  })
})
