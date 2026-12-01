import { describe, expect, it, vi } from 'vitest'
import { createAccount, makeCounter, makeIndexGetters, once } from './00-01-closures'

describe('00-01 closures', () => {
  it('makeCounter increments from start', () => {
    const c = makeCounter(10)
    expect(c()).toBe(10)
    expect(c()).toBe(11)
    expect(c()).toBe(12)
  })

  it('makeIndexGetters returns correct indices', () => {
    const getters = makeIndexGetters(5)
    expect(getters.map((g) => g())).toEqual([0, 1, 2, 3, 4])
  })

  it('createAccount enforces balance rules', () => {
    const a = createAccount(100)
    a.deposit(50)
    expect(a.getBalance()).toBe(150)
    a.withdraw(40)
    expect(a.getBalance()).toBe(110)
    expect(() => a.withdraw(200)).toThrow('insufficient')
    expect(a.getBalance()).toBe(110)
  })

  it('once runs only once', () => {
    const fn = vi.fn(() => 42)
    const o = once(fn)
    expect(o()).toBe(42)
    expect(o()).toBe(42)
    expect(fn).toHaveBeenCalledTimes(1)
  })
})
