import { describe, expect, it } from 'vitest'
import { predictOrder, runSchedule } from './01-01-event-loop'

describe('01-01 event loop', () => {
  it('predictOrder matches actual schedule', async () => {
    const actual: string[] = []
    await runSchedule((l) => actual.push(l))
    expect(predictOrder()).toEqual(actual)
    expect(actual).toEqual([
      'sync-1',
      'sync-2',
      'micro-1',
      'micro-2',
      'timeout-1',
      'micro-in-timeout'
    ])
  })
})
