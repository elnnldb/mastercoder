import { describe, expect, it } from 'vitest'
import {
  needsTopLevelAwaitDownlevel,
  negotiateTarget,
  resolveEntry,
  runtimeKind
} from './14-01-ts-emit'

describe('14-01 ts emit mindset', () => {
  it('runtimeKind', () => {
    expect(runtimeKind('a')).toBe('string')
    expect(runtimeKind(1)).toBe('number')
    expect(runtimeKind(null)).toBe('object')
    expect(runtimeKind(() => {})).toBe('function')
  })

  it('negotiateTarget picks weakest', () => {
    expect(
      negotiateTarget([
        { chrome: 110, node: null, es: 2022 },
        { chrome: 90, node: 18, es: 2020 },
        { chrome: null, node: 20, es: 2019 }
      ])
    ).toEqual({ chrome: 90, node: 18, es: 2019 })
  })

  it('resolveEntry', () => {
    expect(
      resolveEntry({
        main: 'cjs.js',
        module: 'esm.js',
        exports: { '.': { import: 'exp.js', require: 'req.js' } }
      })
    ).toBe('exp.js')
    expect(resolveEntry({ main: 'cjs.js', module: 'esm.js' })).toBe('esm.js')
    expect(resolveEntry({ main: 'cjs.js' })).toBe('cjs.js')
    expect(resolveEntry({})).toBeNull()
  })

  it('needsTopLevelAwaitDownlevel', () => {
    expect(needsTopLevelAwaitDownlevel(2020)).toBe(true)
    expect(needsTopLevelAwaitDownlevel(2022)).toBe(false)
  })
})
