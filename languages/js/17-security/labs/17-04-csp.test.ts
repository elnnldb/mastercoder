import { describe, expect, it } from 'vitest'
import { auditCsp, buildCsp, secureSpaCsp } from './17-04-csp'

describe('17-04 CSP', () => {
  it('buildCsp serializes sorted directives', () => {
    expect(
      buildCsp({
        'script-src': ["'self'"],
        'default-src': ["'self'"],
        'object-src': ["'none'"]
      })
    ).toBe("default-src 'self'; object-src 'none'; script-src 'self'")
  })

  it('auditCsp flags unsafe practices', () => {
    const issues = auditCsp("default-src 'self'; script-src 'self' 'unsafe-inline'")
    expect(issues.some((i) => /unsafe-inline/i.test(i))).toBe(true)
    expect(issues.some((i) => /object-src|frame-ancestors/i.test(i))).toBe(true)
  })

  it('secureSpaCsp baseline', () => {
    const h = secureSpaCsp({ apiOrigin: 'https://api.example.com' })
    expect(h).toMatch(/default-src 'self'/)
    expect(h).toMatch(/object-src 'none'/)
    expect(h).toMatch(/frame-ancestors 'none'/)
    expect(h).toMatch(/connect-src 'self' https:\/\/api\.example\.com/)
    expect(auditCsp(h)).toEqual([])
  })
})
