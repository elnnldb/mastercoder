import { describe, expect, it } from 'vitest'
import { needsPolyfill, supportsFeature, weakestTarget } from './16-01-targets'

describe('16-01 targets', () => {
  it('weakestTarget', () => {
    expect(weakestTarget(['es2022', 'es2019', 'chrome110'])).toBe('es2019')
  })

  it('supportsFeature', () => {
    expect(supportsFeature('es2019', 'optionalChaining')).toBe(false)
    expect(supportsFeature('es2020', 'optionalChaining')).toBe(true)
    expect(supportsFeature('es2020', 'topLevelAwait')).toBe(false)
    expect(supportsFeature('es2022', 'topLevelAwait')).toBe(true)
  })

  it('needsPolyfill', () => {
    expect(needsPolyfill('es2019', 'optionalChaining')).toBe(true)
    expect(needsPolyfill('es2022', 'topLevelAwait')).toBe(false)
  })
})
