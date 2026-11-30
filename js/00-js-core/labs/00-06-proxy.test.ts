import { describe, expect, it, vi } from 'vitest'
import { negativeArray, observable, readonly } from './00-06-proxy'

describe('00-06 proxy', () => {
  it('observable notifies on set', () => {
    const listener = vi.fn()
    const o = observable({ x: 1 }, listener)
    o.x = 2
    expect(o.x).toBe(2)
    expect(listener).toHaveBeenCalledWith('x', 2)
  })

  it('readonly blocks mutation', () => {
    const r = readonly({ a: 1 })
    expect(r.a).toBe(1)
    expect(() => {
      ;(r as { a: number }).a = 2
    }).toThrow(TypeError)
  })

  it('negativeArray', () => {
    const a = negativeArray([10, 20, 30])
    expect(a[-1]).toBe(30)
    expect(a[-2]).toBe(20)
    expect(a[0]).toBe(10)
    a[-1] = 99
    expect(a[2]).toBe(99)
  })
})
