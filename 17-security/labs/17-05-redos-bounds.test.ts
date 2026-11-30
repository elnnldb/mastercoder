import { describe, expect, it } from 'vitest'
import {
  assertBounded,
  isDangerousUserRegex,
  looksLikeEmail
} from './17-05-redos-bounds'

describe('17-05 redos bounds', () => {
  it('assertBounded', () => {
    expect(() => assertBounded('hi', 2)).not.toThrow()
    expect(() => assertBounded('hello', 2)).toThrow(/too long/i)
  })

  it('looksLikeEmail', () => {
    expect(looksLikeEmail('a@b.co')).toBe(true)
    expect(looksLikeEmail('nope')).toBe(false)
    expect(looksLikeEmail('@x.com')).toBe(false)
    expect(looksLikeEmail('a@b')).toBe(false)
  })

  it('isDangerousUserRegex', () => {
    expect(isDangerousUserRegex('(a+)+$')).toBe(true)
    expect(isDangerousUserRegex('^abc$')).toBe(false)
    expect(isDangerousUserRegex('x'.repeat(65))).toBe(true)
  })
})
