import { describe, expect, it, vi } from 'vitest'
import { borrowMethod, createGreeter, softBind } from './00-02-this'

describe('00-02 this', () => {
  it('createGreeter greets with name', () => {
    const g = createGreeter('Ada')
    expect(g.greet('Hello')).toBe('Hello, Ada!')
  })

  it('createGreeter.greetLater preserves this', async () => {
    vi.useFakeTimers()
    const g = createGreeter('Grace')
    const p = g.greetLater('Hi', 100)
    await vi.advanceTimersByTimeAsync(100)
    await expect(p).resolves.toBe('Hi, Grace!')
    vi.useRealTimers()
  })

  it('softBind uses fallback when this is unbound', () => {
    const obj = {
      n: 1,
      add(this: { n: number }, x: number) {
        return this.n + x
      }
    }
    const bound = softBind(obj.add, { n: 10 })
    expect(bound(5)).toBe(15)
    expect(bound.call({ n: 100 }, 5)).toBe(105)
  })

  it('borrowMethod keeps receiver', () => {
    const a = {
      v: 2,
      double(this: { v: number }) {
        return this.v * 2
      }
    }
    const fn = borrowMethod(a, 'double')
    expect(fn()).toBe(4)
  })
})
