import { describe, expect, it } from 'vitest'
import { createCounters } from './21-02-counters'

describe('21-02 counters', () => {
  it('increments with label order independence', () => {
    const c = createCounters()
    c.inc('http_requests', { route: '/a', code: '200' })
    c.inc('http_requests', { code: '200', route: '/a' }, 2)
    c.inc('http_requests', { route: '/a', code: '500' })
    expect(c.get('http_requests', { route: '/a', code: '200' })).toBe(3)
    expect(c.get('http_requests', { route: '/a', code: '500' })).toBe(1)
    expect(c.get('http_requests', { route: '/missing', code: '200' })).toBe(0)
  })

  it('snapshot', () => {
    const c = createCounters()
    c.inc('x')
    expect(c.snapshot()['x|']).toBe(1)
  })
})
