export type BopCarClass = 'GT3' | 'GT4' | 'GT2' | 'GTC' | 'TCX' | 'unknown'

export function getCarClass(id: number): BopCarClass {
  if ([9,18,26,28,29].includes(id)) return 'GTC'
  if (id === 27) return 'TCX'
  if (!Number.isInteger(id)) return 'unknown'
  if (id >= 0 && id <= 36) return 'GT3'
  if (id >= 50 && id <= 61 && id !== 54) return 'GT4'
  if (id >= 80 && id <= 86 && id !== 81) return 'GT2'
  return 'unknown'
}
