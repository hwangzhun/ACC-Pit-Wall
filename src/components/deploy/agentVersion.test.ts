import { describe, expect, it } from 'vitest'
import { bundledAgent, needsUpgrade } from './agentVersion'

describe('Agent release comparison', () => {
  it('uses the bundled release, independent of the desktop and API versions', () => {
    expect(needsUpgrade(bundledAgent)).toBe(false)
    expect(needsUpgrade('v1.2.0', '1.2.1')).toBe(true)
    expect(needsUpgrade('1.1.12', '1.2.1')).toBe(true)
    expect(needsUpgrade('1.2.10', '1.2.9')).toBe(false)
    expect(needsUpgrade('2.0.0', '1.2.1')).toBe(false)
  })
  it('treats unknown versions conservatively', () => {
    for (const v of [undefined, '', 'unknown', '1.2', '1.02.0', '1.1.1-beta.01'])
      expect(needsUpgrade(v)).toBe(false)
  })
  it('orders prereleases but ignores build metadata', () => {
    expect(needsUpgrade('1.2.1+build.2', '1.2.1')).toBe(false)
    expect(needsUpgrade('1.2.1-rc.2', '1.2.1')).toBe(true)
    expect(needsUpgrade('1.2.1-rc.10', '1.2.1-rc.2')).toBe(false)
    expect(needsUpgrade('1.2.1', '1.2.1-rc.2')).toBe(false)
  })
})
