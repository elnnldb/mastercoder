import { describe, expect, it } from 'vitest'
import { all, any, race } from './01-02-combinators'

const delay = <T>(ms: number, value: T, fail = false) =>
  new Promise<T>((resolve, reject) =>
    setTimeout(() => (fail ? reject(new Error(String(value))) : resolve(value)), ms)
  )

describe('01-02 combinators', () => {
  it('all fulfills with array', async () => {
    await expect(all([delay(10, 1), delay(5, 2)])).resolves.toEqual([1, 2])
  })

  it('all rejects on first failure', async () => {
    await expect(all([delay(5, 'x', true), delay(20, 1)])).rejects.toThrow('x')
  })

  it('race takes first settled', async () => {
    await expect(race([delay(30, 'slow'), delay(5, 'fast')])).resolves.toBe('fast')
  })

  it('any ignores rejections until one fulfills', async () => {
    await expect(any([delay(5, 'a', true), delay(10, 'b')])).resolves.toBe('b')
  })

  it('any rejects AggregateError when all fail', async () => {
    await expect(any([delay(5, 'a', true), delay(5, 'b', true)])).rejects.toBeInstanceOf(
      AggregateError
    )
  })
})
