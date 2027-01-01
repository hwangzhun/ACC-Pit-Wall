import {
  defaultSettings,
  defaultConfiguration,
  defaultEvent,
  defaultEventRules,
  defaultAssistRules,
  defaultEntryList,
  defaultBop,
} from '../../src/types/defaults'
import { plans } from '../plans'

const teams = [
  ['Apex North', 27, 30, 'Lin Chen', 'Max Lloyd'],
  ['Sector Red', 51, 32, 'Eli Rossi', 'Kai Lei'],
  ['Harbour GT', 88, 34, 'Alex Lee', 'Mia Wang'],
  ['Cobalt Racing', 12, 35, 'Tom Silva', 'Noah Bell'],
]
export const selected =
  plans.find(
    (p) => p.id === new URLSearchParams(location.search).get('plan'),
  ) || plans[1]

export function example(plan = selected) {
  const relay = plan.id === 'endurance'
  const sessions = plan.minutes
    .map((minutes, i) => ({
      sessionType: ['P', 'Q', 'R'][i],
      dayOfWeekend: 3,
      hourOfDay: 12 + i,
      sessionDurationMinutes: minutes,
      timeMultiplier: relay ? 4 : 1,
    }))
    .filter((s) => s.sessionDurationMinutes)
  const entries = teams.map(
    ([teamName, raceNumber, forcedCarModel, ...names], i) => ({
      teamName,
      raceNumber,
      forcedCarModel,
      defaultGridPosition: -1,
      ballastKg: 0,
      restrictor: 0,
      isServerAdmin: 0,
      overrideCarModelForCustomCar: 0,
      overrideDriverInfo: 1,
      customCar: '',
      drivers: names.slice(0, relay ? 2 : 1).map((name, j) => {
        const [firstName, lastName] = name.split(' ')
        return {
          firstName,
          lastName,
          shortName: lastName.slice(0, 3).toUpperCase(),
          nationality: 0,
          driverCategory: i % 3,
          playerID: 'S000000000000000' + i + j,
        }
      }),
    }),
  )
  return {
    configuration: {
      ...defaultConfiguration(),
      maxConnections: relay ? 48 : 30,
    },
    settings: {
      ...defaultSettings(),
      serverName: 'Pitwall GT Series · ' + plan.track,
      password: 'demo',
    },
    event: {
      ...defaultEvent(),
      track: plan.code,
      sessions,
      ...(plan.code === 'spa' && { sessionOverTimeSeconds: 150 }),
    },
    eventRules: {
      ...defaultEventRules(),
      ...(relay && {
        maxDriversCount: 2,
        mandatoryPitstopCount: 1,
        isMandatoryPitstopSwapDriverRequired: true,
      }),
    },
    assistRules: defaultAssistRules(),
    entryList: { ...defaultEntryList(), entries },
    bop: {
      ...defaultBop(),
      entries: entries.map(({ forcedCarModel }, i) => ({
        track: plan.code,
        carModel: forcedCarModel,
        ballastKg: [10, 5, 0, 15][i],
        restrictor: i % 2,
      })),
    },
  }
}
