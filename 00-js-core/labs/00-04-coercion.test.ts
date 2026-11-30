import { describe, expect, it } from 'vitest'
import { deepEqual, isTruthy, toFiniteNumber } from './00-04-coercion'

describe('00-04 coercion', () => {
  it('deepEqual', () => {
    expect(deepEqual(1, 1)).toBe(true)
    expect(deepEqual(NaN, NaN)).toBe(true)
    expect(deepEqual({ a: 1, b: [2, 3] }, { a: 1, b: [2, 3] })).toBe(true)
    expect(deepEqual({ a: 1 }, { a: 1, b: 2 })).toBe(false)
    expect(deepEqual([1], { 0: 1 })).toBe(false)
  })

  it('toFiniteNumber', () => {
    expect(toFiniteNumber('42')).toBe(42)
    expect(toFiniteNumber(true)).toBe(1)
    expect(toFiniteNumber(null)).toBe(0)
    expect(toFiniteNumber(undefined)).toBeNull()
    expect(toFiniteNumber({})).toBeNull()
    expect(toFiniteNumber(Infinity)).toBeNull()
  })

  it('isTruthy', () => {
    expect(isTruthy(0)).toBe(false)
    expect(isTruthy('')).toBe(false)
    expect(isTruthy(null)).toBe(false)
    expect(isTruthy(undefined)).toBe(false)
    expect(isTruthy(NaN)).toBe(false)
    expect(isTruthy('0')).toBe(true)
    expect(isTruthy([])).toBe(true)
    expect(isTruthy({})).toBe(true)
  })
})
