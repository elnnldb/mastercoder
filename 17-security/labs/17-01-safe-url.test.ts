import { describe, expect, it } from 'vitest'
import { safeHref, safeLinkProps } from './17-01-safe-url'

describe('17-01 safe url', () => {
  it('allows http(s)', () => {
    expect(safeHref('https://example.com/a')).toBe('https://example.com/a')
    expect(safeHref('http://example.com')).toBe('http://example.com')
  })

  it('rejects dangerous schemes', () => {
    expect(safeHref('javascript:alert(1)')).toBeNull()
    expect(safeHref('data:text/html,hi')).toBeNull()
    expect(safeHref('  JAVASCRIPT:alert(1)  ')).toBeNull()
  })

  it('relative optional', () => {
    expect(safeHref('/path', { allowRelative: true })).toBe('/path')
    expect(safeHref('/path', { allowRelative: false })).toBeNull()
  })

  it('safeLinkProps', () => {
    expect(safeLinkProps('https://ok.com')).toEqual({ href: 'https://ok.com' })
    expect(safeLinkProps('javascript:alert(1)')).toEqual({
      href: '#',
      'aria-disabled': true
    })
  })
})
