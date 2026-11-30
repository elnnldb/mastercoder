import { describe, expect, it } from 'vitest'
import { formatDateUTC, formatMoney, formatRelative } from './19-01-intl'

describe('19-01 intl', () => {
  it('formatMoney', () => {
    expect(formatMoney(1234.5, 'en-US', 'USD')).toBe('$1,234.50')
  })

  it('formatDateUTC', () => {
    const s = formatDateUTC('2024-01-05', 'en-US')
    expect(s).toMatch(/Jan/)
    expect(s).toMatch(/5/)
    expect(s).toMatch(/2024/)
  })

  it('formatRelative', () => {
    const a = new Date('2024-01-01T00:00:00Z')
    const b = new Date('2024-01-01T00:00:30Z')
    expect(formatRelative(a, b, 'en')).toMatch(/second|30/i)
  })
})
