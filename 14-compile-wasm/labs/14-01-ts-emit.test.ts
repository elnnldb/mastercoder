import { describe, expect, it } from 'vitest'
import { detectCapabilities, resolveEntry, runtimeKind } from './14-01-ts-emit'

describe('14-01 ts emit mindset', () => {
  it('runtimeKind', () => {
    expect(runtimeKind('a')).toBe('string')
    expect(runtimeKind(1)).toBe('number')
    expect(runtimeKind(null)).toBe('object')
    expect(runtimeKind(() => {})).toBe('function')
  })

  it('detectCapabilities', () => {
    const c = detectCapabilities()
    expect(c.esm).toBe(true)
    expect(c.bigInt).toBe(true)
    expect(c.abortController).toBe(true)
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
})
