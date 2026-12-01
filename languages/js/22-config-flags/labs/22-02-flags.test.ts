import { describe, expect, it } from 'vitest'
import { createFlagStore } from './22-02-flags'

describe('22-02 flags', () => {
  it('default and override', () => {
    const flags = createFlagStore()
    expect(flags.isEnabled('new_checkout', false)).toBe(false)
    expect(flags.isEnabled('legacy', true)).toBe(true)
    flags.set('new_checkout', true)
    expect(flags.isEnabled('new_checkout', false)).toBe(true)
    flags.clear('new_checkout')
    expect(flags.isEnabled('new_checkout', false)).toBe(false)
  })

  it('whenEnabled gates', () => {
    const flags = createFlagStore({ x: true })
    expect(flags.whenEnabled('x', false, () => 1)).toBe(1)
    expect(flags.whenEnabled('y', false, () => 1)).toBeUndefined()
  })
})
