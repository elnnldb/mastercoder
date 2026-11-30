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
    // Remove @ts-expect-error when DeepReadonly is recursive
    // @ts-expect-error TODO: DeepReadonly should make nested props readonly
    expectTypeOf<DR['a']>().toEqualTypeOf<{ readonly b: number }>()

    type P = PickByValue<{ a: string; b: number; c: string }, string>
    // Remove @ts-expect-error when PickByValue filters by value type
    // @ts-expect-error TODO: PickByValue should keep only string fields
    expectTypeOf<P>().toEqualTypeOf<{ a: string; c: string }>()

    type A = AwaitedLike<Promise<number>>
    // Remove @ts-expect-error when AwaitedLike uses conditional + infer
    // @ts-expect-error TODO: AwaitedLike<Promise<number>> should be number
    expectTypeOf<A>().toEqualTypeOf<number>()

    const u: UserId = asUserId('u1')
    const s: ScanId = asScanId('s1')
    expect(u).toBe('u1')
    expect(s).toBe('s1')
  })
})
