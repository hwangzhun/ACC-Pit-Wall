import { describe, expect, it } from 'vitest'
import { average, duration, time, cup, order, type Car } from './model'

describe('timing', () => {
  it('handles missing laps, long sessions and zero remaining', () => {
    expect(time(2147483647)).toBe('—')
    expect(time(null)).toBe('—')
    expect(time(0)).toBe('—')
    expect(time(137634)).toBe('2:17.634')
    expect(duration(0)).toBe('00:00:00')
    expect(duration(90000000)).toBe('25:00:00')
  })
  it('never counts unknown validity or invalid laps as normal laps', () => {
    const laps = [90000, 91000, 92000, 93000, 94000, 95000, 1000, 2000].map((time, i) => ({
      time,
      number: i + 1,
      valid: i === 7 ? null : i < 6,
      splits: []
    }))
    expect(average(laps)).toBe('1:33.000')
    expect(average(laps.slice(2))).toBe('—')
  })
  it('keeps duplicate numbers distinct and does not infer position from pace', () => {
    const rows = [
      { id: 1, number: 7, pos: 3 },
      { id: 2, number: 7, pos: 1 },
      { id: 3, number: 2, pos: 2 }
    ] as Car[]
    expect(order(rows, true).map((c) => c.id)).toEqual([2, 3, 1])
    expect(order(rows, false).map((c) => c.id)).toEqual([3, 1, 2])
    expect(cup(1)).toBe('PRO-AM')
  })
})
