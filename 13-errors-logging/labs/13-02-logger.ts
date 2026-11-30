/**
 * Lab 13-02 — structured logger with redaction
 */

export type LogLevel = 'debug' | 'info' | 'warn' | 'error'

export type LogRecord = {
  level: LogLevel
  msg: string
  time: number
  [key: string]: unknown
}

export type Sink = (rec: LogRecord) => void

export type Logger = {
  debug: (msg: string, fields?: Record<string, unknown>) => void
  info: (msg: string, fields?: Record<string, unknown>) => void
  warn: (msg: string, fields?: Record<string, unknown>) => void
  error: (msg: string, fields?: Record<string, unknown>) => void
  child: (extra: Record<string, unknown>) => Logger
}

const SECRET_KEYS = new Set(['password', 'token', 'authorization', 'cookie', 'secret'])

/** Deep-ish redact: replace values for secret keys with '***' */
export function redact(input: Record<string, unknown>): Record<string, unknown> {
  const out: Record<string, unknown> = {}
  for (const [key, value] of Object.entries(input)) {
    if (SECRET_KEYS.has(key)) {
      out[key] = '***'
      continue
    }
    // One nested level of plain objects — enough for request-shaped fields.
    if (value !== null && typeof value === 'object' && !Array.isArray(value)) {
      const nested: Record<string, unknown> = {}
      for (const [nk, nv] of Object.entries(value as Record<string, unknown>)) {
        nested[nk] = SECRET_KEYS.has(nk) ? '***' : nv
      }
      out[key] = nested
    } else {
      out[key] = value
    }
  }
  return out
}

export function createLogger(sink: Sink, bindings: Record<string, unknown> = {}): Logger {
  const log = (level: LogLevel, msg: string, fields: Record<string, unknown> = {}) => {
    // Bindings first, then call fields; redact before the sink sees secrets.
    const merged = redact({ ...bindings, ...fields })
    sink({ level, msg, time: Date.now(), ...merged })
  }

  const logger: Logger = {
    debug: (msg, fields) => log('debug', msg, fields),
    info: (msg, fields) => log('info', msg, fields),
    warn: (msg, fields) => log('warn', msg, fields),
    error: (msg, fields) => log('error', msg, fields),
    child(extra: Record<string, unknown>): Logger {
      // Child inherits parent bindings and adds request/scope fields.
      return createLogger(sink, { ...bindings, ...extra })
    }
  }
  return logger
}

export { SECRET_KEYS }
