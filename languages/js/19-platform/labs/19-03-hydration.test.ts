import { describe, expect, it } from 'vitest'
import {
  auditPropsForHydration,
  hydrationSafe,
  isClientOnlyValue
} from './19-03-hydration'

describe('19-03 hydration', () => {
  it('isClientOnlyValue', () => {
    expect(isClientOnlyValue(new Date())).toBe(true)
    expect(isClientOnlyValue(() => {})).toBe(true)
    expect(isClientOnlyValue('ok')).toBe(false)
    expect(isClientOnlyValue(1)).toBe(false)
  })

  it('hydrationSafe', () => {
    expect(hydrationSafe('server', 'client-fallback')).toBe('server')
    expect(hydrationSafe(undefined, 'client-fallback')).toBe('client-fallback')
  })

  it('auditPropsForHydration', () => {
    expect(
      auditPropsForHydration({
        title: 'x',
        now: new Date(),
        onClick: () => {},
        count: 1
      }).sort()
    ).toEqual(['now', 'onClick'])
  })
})
