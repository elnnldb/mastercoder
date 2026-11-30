import { describe, expect, it } from 'vitest'
import { normalizeFinding, parseSeverity, topNHigh } from './11-03-pure-domain'

describe('11-03 pure domain', () => {
  it('parse + normalize', () => {
    expect(parseSeverity('HIGH')).toBe('high')
    expect(parseSeverity('nope')).toBeNull()
    expect(normalizeFinding({ id: '1', severity: 'medium', title: 'X' })).toEqual({
      id: '1',
      severity: 'medium',
      title: 'X'
    })
    expect(normalizeFinding({ id: '1', severity: 'lol', title: 'X' })).toBeNull()
  })

  it('topNHigh pure', () => {
    const input = [
      { id: 'a', severity: 'high' as const, title: 'A' },
      { id: 'b', severity: 'low' as const, title: 'B' },
      { id: 'c', severity: 'high' as const, title: 'C' },
      { id: 'd', severity: 'high' as const, title: 'D' }
    ]
    const out = topNHigh(input, 2)
    expect(out.map((f) => f.id)).toEqual(['a', 'c'])
    expect(input).toHaveLength(4)
  })
})
