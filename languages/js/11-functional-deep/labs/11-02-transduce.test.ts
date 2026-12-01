import { describe, expect, it } from 'vitest'
import { filterR, intoArray, mapR, transduce, type Reducer } from './11-02-transduce'

describe('11-02 transduce', () => {
  it('maps and filters in one pass', () => {
    // filter n > 2, then map * 10
    const pipeline = <A>(r: Reducer<A, number>): Reducer<A, number> =>
      filterR<number>((n) => n > 2)(mapR<number, number>((n) => n * 10)(r))

    const result = transduce(pipeline, intoArray, [] as number[], [1, 2, 3, 4])
    expect(result).toEqual([30, 40])
  })
})
