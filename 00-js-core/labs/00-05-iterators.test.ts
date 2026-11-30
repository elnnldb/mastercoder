import { describe, expect, it } from 'vitest'
import { filterIter, mapIter, paginate, range, take } from './00-05-iterators'

describe('00-05 iterators', () => {
  it('range', () => {
    expect([...range(1, 4)]).toEqual([1, 2, 3])
    expect([...range(5, 5)]).toEqual([])
  })

  it('lazy pipeline', () => {
    const result = [
      ...take(
        filterIter(
          mapIter(range(1, 100), (n) => n * n),
          (n) => n % 2 === 0
        ),
        3
      )
    ]
    expect(result).toEqual([4, 16, 36])
  })

  it('paginate', async () => {
    const pages = [[1, 2], [3], null] as const
    let i = 0
    const fetchPage = async () => {
      const p = pages[i++]
      return p === null || p === undefined ? null : [...p]
    }
    const out: number[] = []
    for await (const v of paginate(fetchPage)) out.push(v)
    expect(out).toEqual([1, 2, 3])
  })
})
