import { describe, expect, it } from 'vitest'
import { createStaleSafeLoader } from './15-01-stale-async'

describe('15-01 stale async', () => {
  it('ignores outdated resolution', async () => {
    let resolveA!: (v: string) => void
    let resolveB!: (v: string) => void
    const fetchFn = (key: string) =>
      new Promise<string>((resolve) => {
        if (key === 'a') resolveA = resolve
        else resolveB = resolve
      })

    const loader = createStaleSafeLoader(fetchFn)
    const p1 = loader.load('a')
    const p2 = loader.load('b')
    resolveA('STALE')
    await p1
    expect(loader.getState()).toMatchObject({ status: 'loading' })
    resolveB('FRESH')
    await p2
    expect(loader.getState()).toEqual({ status: 'success', requestId: 2, data: 'FRESH' })
  })
})
