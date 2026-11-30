import { describe, expect, it } from 'vitest'
import { runWorkerPool, shouldOffload } from './15-05-worker-pool'

describe('15-05 worker pool', () => {
  it('runs with concurrency and preserves order', async () => {
    let inflight = 0
    let max = 0
    const tasks = [1, 2, 3, 4, 5].map((n) => ({ id: String(n), input: n }))
    const out = await runWorkerPool(tasks, 2, async (n) => {
      inflight++
      max = Math.max(max, inflight)
      await new Promise((r) => setTimeout(r, 15))
      inflight--
      if (n === 3) throw new Error('boom')
      return n * 10
    })
    expect(max).toBeLessThanOrEqual(2)
    expect(out).toEqual([
      { id: '1', ok: true, value: 10 },
      { id: '2', ok: true, value: 20 },
      { id: '3', ok: false, error: 'boom' },
      { id: '4', ok: true, value: 40 },
      { id: '5', ok: true, value: 50 }
    ])
  })

  it('shouldOffload heuristic', () => {
    expect(shouldOffload({ bytes: 2_000_000 })).toBe(true)
    expect(shouldOffload({ itemCount: 10_000 })).toBe(true)
    expect(shouldOffload({ bytes: 10, itemCount: 10 })).toBe(false)
  })
})
