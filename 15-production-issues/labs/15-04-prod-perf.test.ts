import { describe, expect, it, vi } from 'vitest'
import { batchFetch, selectVisible } from './15-04-prod-perf'

describe('15-04 prod perf', () => {
  it('batchFetch one round-trip ordered', async () => {
    const fetchMany = vi.fn(async (ids: string[]) =>
      ids
        .filter((id) => id !== 'missing')
        .map((id) => ({ id, name: id, active: true }))
        .reverse()
    )
    const rows = await batchFetch(['a', 'missing', 'b'], fetchMany)
    expect(fetchMany).toHaveBeenCalledTimes(1)
    expect(rows.map((r) => r.id)).toEqual(['a', 'b'])
  })

  it('selectVisible one-pass filter', () => {
    const rows = [
      { id: '1', name: 'Alpha', active: true },
      { id: '2', name: 'beta', active: false },
      { id: '3', name: 'ALPACA', active: true },
      { id: '4', name: 'gamma', active: true }
    ]
    expect(selectVisible(rows, 'al', 10).map((r) => r.id)).toEqual(['1', '3'])
    expect(selectVisible(rows, 'a', 1).map((r) => r.id)).toEqual(['1'])
  })
})
