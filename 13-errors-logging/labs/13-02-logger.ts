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

const SECRET_KEYS = new Set(['password', 'token', 'authorization', 'cookie', 'secret'])

/** Deep-ish redact: replace values for secret keys with '***' */
export function redact(input: Record<string, unknown>): Record<string, unknown> {
  // TODO: shallow + one-level nested plain objects
  throw new Error('TODO: redact')
}

export function createLogger(sink: Sink, bindings: Record<string, unknown> = {}) {
  const log = (level: LogLevel, msg: string, fields: Record<string, unknown> = {}) => {
    // TODO: merge bindings + fields, redact, sink with time Date.now()
    throw new Error('TODO: log')
  }

  return {
    debug: (msg: string, fields?: Record<string, unknown>) => log('debug', msg, fields),
    info: (msg: string, fields?: Record<string, unknown>) => log('info', msg, fields),
    warn: (msg: string, fields?: Record<string, unknown>) => log('warn', msg, fields),
    error: (msg: string, fields?: Record<string, unknown>) => log('error', msg, fields),
    child(extra: Record<string, unknown>) {
      // TODO: return logger with merged bindings
      throw new Error('TODO: child')
    }
  }
}

export type Logger = ReturnType<typeof createLogger>
