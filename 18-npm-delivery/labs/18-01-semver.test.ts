import { describe, expect, it } from 'vitest'
import { bump, compare, parseSemver } from './18-01-semver'

describe('18-01 semver', () => {
  it('parseSemver', () => {
    expect(parseSemver('v1.2.3')).toEqual({ major: 1, minor: 2, patch: 3 })
    expect(() => parseSemver('nope')).toThrow()
  })

  it('bump', () => {
    expect(bump('1.2.3', ['fix'])).toBe('1.2.4')
    expect(bump('1.2.3', ['fix', 'feature'])).toBe('1.3.0')
    expect(bump('1.2.3', ['feature', 'breaking'])).toBe('2.0.0')
  })

  it('compare', () => {
    expect(compare('1.0.0', '1.0.1')).toBe(-1)
    expect(compare('2.0.0', '1.9.9')).toBe(1)
    expect(compare('1.2.3', '1.2.3')).toBe(0)
  })
})
