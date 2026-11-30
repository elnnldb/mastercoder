import { describe, expect, it } from 'vitest'
import { allSettled } from './01-05-allsettled'

const delay = <T>(ms: number, value: T, fail = false) =>
  new Promise<T>((resolve, reject) =>
    setTimeout(() => (fail ? reject(new Error(String(value))) : resolve(value)), ms)
  )

describe('01-05 allSettled', () => {
  it('collects fulfillments and rejections without throwing', async () => {
    const out = await allSettled([delay(5, 1), delay(5, 'x', true), delay(5, 3)])
    expect(out).toEqual([
      { status: 'fulfilled', value: 1 },
      { status: 'rejected', reason: expect.objectContaining({ message: 'x' }) },
      { status: 'fulfilled', value: 3 }
    ])
  })
})
