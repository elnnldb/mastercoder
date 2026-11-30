import { describe, expect, it, expectTypeOf } from 'vitest'
import {
  area,
  asScanId,
  asUserId,
  type AwaitedLike,
  type DeepReadonly,
  type PickByValue,
  type ScanId,
  type UserId
} from './02-01-advanced-types'

describe('02-01 advanced types', () => {
  it('area', () => {
    expect(area({ kind: 'circle', radius: 2 })).toBeCloseTo(Math.PI * 4)
    expect(area({ kind: 'rect', w: 3, h: 4 })).toBe(12)
  })

  it('type-level checks', () => {
    type DR = DeepReadonly<{ a: { b: number } }>
    expectTypeOf<DR['a']>().toMatchTypeOf<{ readonly b: number }>()

    type P = PickByValue<{ a: string; b: number; c: string }, string>
    expectTypeOf<P>().toMatchTypeOf<{ a: string; c: string }>()

    type A = AwaitedLike<Promise<number>>
    expectTypeOf<A>().toEqualTypeOf<number>()

    const u: UserId = asUserId('u1')
    const s: ScanId = asScanId('s1')
    expect(u).toBe('u1')
    expect(s).toBe('s1')
  })
})
