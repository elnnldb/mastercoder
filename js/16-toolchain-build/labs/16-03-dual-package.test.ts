import { describe, expect, it } from 'vitest'
import { hasDualPackageHazard, resolveExport, type Pkg } from './16-03-dual-package'

describe('16-03 dual package', () => {
  const pkg: Pkg = {
    name: 'demo',
    main: './cjs/index.js',
    module: './esm/index.js',
    exports: {
      '.': {
        types: './dist/index.d.ts',
        import: './esm/index.js',
        require: './cjs/index.js'
      },
      './utils': {
        import: './esm/utils.js',
        require: './cjs/utils.js'
      }
    }
  }

  it('resolves exports', () => {
    expect(resolveExport(pkg, '.', 'import')).toBe('./esm/index.js')
    expect(resolveExport(pkg, '.', 'require')).toBe('./cjs/index.js')
    expect(resolveExport(pkg, './utils', 'import')).toBe('./esm/utils.js')
  })

  it('fallback without exports', () => {
    expect(resolveExport({ name: 'x', main: './i.js' }, '.', 'require')).toBe('./i.js')
    expect(resolveExport({ name: 'x', module: './e.js', main: './i.js' }, '.', 'import')).toBe(
      './e.js'
    )
  })

  it('dual hazard', () => {
    expect(hasDualPackageHazard(pkg)).toBe(true)
    expect(
      hasDualPackageHazard({
        name: 'safe',
        exports: { '.': { import: './i.mjs', require: './i.mjs' } }
      })
    ).toBe(false)
  })
})
