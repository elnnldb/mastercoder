import { describe, expect, it } from 'vitest'
import { isSafeKey, safeDeepMerge } from './17-02-safe-merge'

describe('17-02 safe merge', () => {
  it('isSafeKey', () => {
    expect(isSafeKey('name')).toBe(true)
    expect(isSafeKey('__proto__')).toBe(false)
    expect(isSafeKey('constructor')).toBe(false)
  })

  it('merges without polluting', () => {
    const base = { a: 1, nested: { x: 1 } }
    const poisoned = JSON.parse('{"nested":{"y":2},"__proto__":{"polluted":true}}')
    const out = safeDeepMerge(base, poisoned)
    expect(out).toEqual({ a: 1, nested: { x: 1, y: 2 } })
    expect(base).toEqual({ a: 1, nested: { x: 1 } })
    expect(({} as { polluted?: boolean }).polluted).toBeUndefined()
  })
})
