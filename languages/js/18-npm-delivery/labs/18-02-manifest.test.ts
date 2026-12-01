import { describe, expect, it } from 'vitest'
import { buildManifest, validateForPublish } from './18-02-manifest'

describe('18-02 manifest', () => {
  it('buildManifest', () => {
    const pkg = buildManifest({
      name: '@acme/result',
      version: '1.0.0',
      description: 'Result type',
      importEntry: './dist/index.js',
      requireEntry: './dist/index.cjs',
      typesEntry: './dist/index.d.ts',
      peerReact: '>=18'
    })
    expect(pkg.name).toBe('@acme/result')
    expect(pkg.type).toBe('module')
    expect(pkg.files).toEqual(['dist'])
    expect(pkg.sideEffects).toBe(false)
    expect(pkg.license).toBe('MIT')
    expect(pkg.exports).toEqual({
      '.': {
        types: './dist/index.d.ts',
        import: './dist/index.js',
        require: './dist/index.cjs'
      }
    })
    expect(pkg.peerDependencies).toEqual({ react: '>=18' })
  })

  it('validateForPublish', () => {
    expect(validateForPublish({ name: 'x', version: '1.0.0', main: './i.js' })).toEqual([])
    expect(validateForPublish({ version: '1.0.0' }).length).toBeGreaterThan(0)
    expect(validateForPublish({ name: 'x', version: 'nope', main: './i.js' }).length).toBeGreaterThan(
      0
    )
  })
})
