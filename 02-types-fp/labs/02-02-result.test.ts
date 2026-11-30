import { describe, expect, it } from 'vitest'
import { err, flatMap, map, mapErr, ok, parsePositiveInt, unwrapOr } from './02-02-result'

describe('02-02 Result', () => {
  it('map / flatMap / mapErr / unwrapOr', () => {
    expect(map(ok(2), (n) => n * 2)).toEqual(ok(4))
    expect(map(err('e'), (n: number) => n * 2)).toEqual(err('e'))
    expect(flatMap(ok(2), (n) => ok(n + 1))).toEqual(ok(3))
    expect(flatMap(ok(2), () => err('no'))).toEqual(err('no'))
    expect(mapErr(err('x'), (e) => e.toUpperCase())).toEqual(err('X'))
    expect(unwrapOr(err('x'), 7)).toBe(7)
    expect(unwrapOr(ok(3), 7)).toBe(3)
  })

  it('parsePositiveInt', () => {
    expect(parsePositiveInt('42')).toEqual(ok(42))
    expect(parsePositiveInt('0').ok).toBe(false)
    expect(parsePositiveInt('-1').ok).toBe(false)
    expect(parsePositiveInt('nope').ok).toBe(false)
  })
})
