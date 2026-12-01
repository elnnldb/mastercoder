import { describe, expect, it, vi } from 'vitest'
import { createLogger, redact } from './13-02-logger'

describe('13-02 logger', () => {
  it('redacts secrets', () => {
    expect(
      redact({ user: 'a', token: 'secret', nested: { password: 'p', ok: 1 } })
    ).toEqual({ user: 'a', token: '***', nested: { password: '***', ok: 1 } })
  })

  it('writes structured records and child bindings', () => {
    const sink = vi.fn()
    const log = createLogger(sink, { service: 'archive' })
    log.info('pull start', { scanId: 1, token: 'abc' })
    expect(sink).toHaveBeenCalledTimes(1)
    const rec = sink.mock.calls[0]![0]
    expect(rec.level).toBe('info')
    expect(rec.msg).toBe('pull start')
    expect(rec.service).toBe('archive')
    expect(rec.scanId).toBe(1)
    expect(rec.token).toBe('***')
    expect(typeof rec.time).toBe('number')

    const child = log.child({ requestId: 'r1' })
    child.error('fail')
    const rec2 = sink.mock.calls[1]![0]
    expect(rec2.service).toBe('archive')
    expect(rec2.requestId).toBe('r1')
  })
})
