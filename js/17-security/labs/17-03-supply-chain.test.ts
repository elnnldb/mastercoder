import { describe, expect, it } from 'vitest'
import { auditDeps, isMajorBump, majorVersion } from './17-03-supply-chain'

describe('17-03 supply chain', () => {
  it('auditDeps', () => {
    const violations = auditDeps(
      [
        { name: 'left-pad', version: '1.0.0' },
        { name: 'nice', version: '2.0.0', scripts: { postinstall: 'node x.js' } },
        { name: '@company/app', version: '1.0.0' },
        { name: 'other', version: '1.0.0' }
      ],
      {
        deny: ['left-pad'],
        denyInstallScripts: true,
        allowScopes: ['@company/']
      }
    )
    const names = violations.map((v) => v.name).sort()
    expect(names).toEqual(['left-pad', 'nice', 'other'])
  })

  it('majorVersion / isMajorBump', () => {
    expect(majorVersion('^1.2.3')).toBe(1)
    expect(majorVersion('v2.0.0')).toBe(2)
    expect(isMajorBump('1.9.0', '2.0.0')).toBe(true)
    expect(isMajorBump('1.9.0', '1.10.0')).toBe(false)
  })
})
