import { describe, expect, it } from 'vitest'
import { predictOrder, runSchedule } from './01-01-event-loop'

describe('01-01 event loop', () => {
  it('predictOrder matches actual schedule (no hardcoding allowed by copying test)', async () => {
    const actual: string[] = []
    await runSchedule((l) => actual.push(l))
    const predicted = predictOrder()
    expect(predicted).toEqual(actual)
    // Structural checks — force understanding, not a pasted array from this file alone
    expect(predicted[0]).toBe('sync-1')
    expect(predicted[1]).toBe('sync-2')
    expect(predicted.indexOf('micro-1')).toBeLessThan(predicted.indexOf('timeout-1'))
    expect(predicted.indexOf('micro-2')).toBeLessThan(predicted.indexOf('timeout-1'))
    expect(predicted.indexOf('micro-in-timeout')).toBeGreaterThan(predicted.indexOf('timeout-1'))
    expect(predicted).toHaveLength(6)
  })
})
