import { describe, expect, it } from 'vitest'
import { SeverityRegistry, cvssStrategy, keywordStrategy } from './09-02-ocp-strategy'

describe('09-02 OCP strategy', () => {
  it('registry dispatches without switch edits', () => {
    const reg = new SeverityRegistry()
    reg.register(cvssStrategy)
    reg.register(keywordStrategy)
    expect(reg.score('cvss', { id: '1', title: 'XSS', cvss: 9.1 })).toBe('critical')
    expect(reg.score('cvss', { id: '2', title: 'Info', cvss: 2 })).toBe('low')
    expect(reg.score('keyword', { id: '3', title: 'Blind SQLi', cvss: 1 })).toBe('critical')
    expect(reg.score('keyword', { id: '4', title: 'Misc', cvss: 1 })).toBe('medium')
  })

  it('unknown strategy throws', () => {
    const reg = new SeverityRegistry()
    expect(() =>
      reg.score('nope', { id: '1', title: 'x', cvss: 1 })
    ).toThrow(/unknown|not found|missing/i)
  })
})
