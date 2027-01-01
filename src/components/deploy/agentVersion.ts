// Both source archives and release builds get the target from agent/Cargo.toml.
export const bundledAgent = __AGENT_VERSION__

function parse(value: string) {
  const match =
    /^v?(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-([a-zA-Z0-9-]+(?:\.[a-zA-Z0-9-]+)*))?(?:\+[a-zA-Z0-9-]+(?:\.[a-zA-Z0-9-]+)*)?$/.exec(
      value.trim(),
    )
  if (!match) return null
  const parts = match.slice(1, 4).map(Number)
  const pre = match[4]?.split('.') ?? []
  if (!parts.every(Number.isSafeInteger) || pre.some((s) => /^0\d+$/.test(s))) return null
  return { parts, pre }
}

export function needsUpgrade(current?: string, target = bundledAgent) {
  const a = parse(current || ''),
    b = parse(target)
  if (!a || !b) return false
  for (let i = 0; i < 3; i++) {
    if (a.parts[i] !== b.parts[i]) return a.parts[i] < b.parts[i]
  }
  if (!a.pre.length || !b.pre.length) return a.pre.length > 0
  for (let i = 0; i < Math.min(a.pre.length, b.pre.length); i++) {
    const x = a.pre[i],
      y = b.pre[i]
    if (x === y) continue
    const numeric = /^\d+$/
    if (numeric.test(x) && numeric.test(y)) return BigInt(x) < BigInt(y)
    if (numeric.test(x) !== numeric.test(y)) return numeric.test(x)
    return x < y
  }
  return a.pre.length < b.pre.length
}
