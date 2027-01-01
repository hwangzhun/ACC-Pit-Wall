import { TRACKS } from '../../src/types/defaults'
export { transformServerBopToEntries } from '../../src/services/lfmApi.ts'

export async function getLfmBopStatus() {
  return { success: true, exists: false }
}
export async function fetchAllLfmBop() {
  const data = TRACKS.flatMap((track, index) =>
    [25, 30, 31, 32, 33, 34, 35, 53, 80, 27, 28].map((carModel, i) => ({
      track,
      carModel,
      ballastKg: ((index + i) % 6) * 3,
      restrictor: i % 3,
      carClass: ['GT4', 'GT2', 'TCX', 'GTC'][i - 7] ?? 'GT3',
    })),
  )
  return { success: true, data, skipped: 0, fromCache: false }
}
export const refreshLfmBopCache = fetchAllLfmBop
