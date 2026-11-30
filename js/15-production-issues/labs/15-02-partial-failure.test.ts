import { describe, expect, it } from 'vitest'
import { runBatch } from './15-02-partial-failure'

describe('15-02 partial failure', () => {
  it('aggregates successes and failures', async () => {
    const summary = await runBatch(['a', 'b', 'c'], async (id) => {
      if (id === 'b') throw new Error('boom')
      return id.toUpperCase()
    })
    expect(summary.ok).toBe(false)
    expect(summary.succeeded).toEqual([
      { id: 'a', value: 'A' },
      { id: 'c', value: 'C' }
    ])
    expect(summary.failed).toEqual([{ id: 'b', error: 'boom' }])
  })

  it('ok when all succeed', async () => {
    const summary = await runBatch(['x'], async (id) => id)
    expect(summary.ok).toBe(true)
    expect(summary.failed).toEqual([])
  })
})
