import { describe, expect, it } from 'vitest'
import { asyncPool } from './01-04-async-pool'

describe('01-04 async pool', () => {
  it('limits concurrency and preserves order', async () => {
    let inFlight = 0
    let maxInFlight = 0
    const items = [1, 2, 3, 4, 5, 6]
    const result = await asyncPool(items, 2, async (n) => {
      inFlight++
      maxInFlight = Math.max(maxInFlight, inFlight)
      await new Promise((r) => setTimeout(r, 20))
      inFlight--
      return n * 10
    })
    expect(result).toEqual([10, 20, 30, 40, 50, 60])
    expect(maxInFlight).toBeLessThanOrEqual(2)
    expect(maxInFlight).toBeGreaterThan(1)
  })
})
