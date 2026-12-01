import { describe, expect, it } from 'vitest'
import { parseEnv } from './22-01-env-schema'

describe('22-01 env schema', () => {
  const schema = {
    HOST: { type: 'string' as const },
    PORT: { type: 'int' as const },
    WORKERS: { type: 'int' as const, default: 4 },
    DEBUG: { type: 'bool' as const, default: false }
  }

  it('parses with defaults', () => {
    const r = parseEnv(schema, { HOST: '0.0.0.0', PORT: '8080' })
    expect(r).toEqual({
      ok: true,
      value: { HOST: '0.0.0.0', PORT: 8080, WORKERS: 4, DEBUG: false }
    })
  })

  it('reports missing required', () => {
    const r = parseEnv(schema, { PORT: '1' })
    expect(r.ok).toBe(false)
    if (!r.ok) expect(r.errors).toContain('missing:HOST')
  })

  it('rejects bad int/bool', () => {
    const r = parseEnv(schema, { HOST: 'h', PORT: 'nope', DEBUG: 'yes' })
    expect(r.ok).toBe(false)
    if (!r.ok) {
      expect(r.errors).toContain('invalid:PORT')
      expect(r.errors).toContain('invalid:DEBUG')
    }
  })

  it('parses bool true', () => {
    const r = parseEnv(schema, { HOST: 'h', PORT: '3', DEBUG: 'true', WORKERS: '2' })
    expect(r).toEqual({
      ok: true,
      value: { HOST: 'h', PORT: 3, WORKERS: 2, DEBUG: true }
    })
  })
})
