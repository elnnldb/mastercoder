/**
 * Lab 22-01 — Env schema
 *
 * Tiny typed env parser — no Zod required. Required keys fail; optional
 * keys use defaults; bool/int coercion is explicit.
 */

export type FieldSpec =
  | { type: 'string'; default?: string }
  | { type: 'int'; default?: number }
  | { type: 'bool'; default?: boolean }

export type Schema = Record<string, FieldSpec>

export type ParseOk<T> = { ok: true; value: T }
export type ParseErr = { ok: false; errors: string[] }
export type ParseResult<T> = ParseOk<T> | ParseErr

type Inferred<S extends Schema> = {
  [K in keyof S]: S[K] extends { type: 'string' }
    ? string
    : S[K] extends { type: 'int' }
      ? number
      : S[K] extends { type: 'bool' }
        ? boolean
        : never
}

function hasDefault(spec: FieldSpec): boolean {
  return Object.prototype.hasOwnProperty.call(spec, 'default')
}

function parseBool(raw: string): boolean | undefined {
  if (raw === '1' || raw === 'true' || raw === 'TRUE') return true
  if (raw === '0' || raw === 'false' || raw === 'FALSE') return false
  return undefined
}

export function parseEnv<S extends Schema>(
  schema: S,
  env: Record<string, string | undefined>
): ParseResult<Inferred<S>> {
  const errors: string[] = []
  const value: Record<string, unknown> = {}

  for (const key of Object.keys(schema) as (keyof S & string)[]) {
    const spec = schema[key]
    const raw = env[key]

    if (raw === undefined || raw === '') {
      if (hasDefault(spec)) {
        value[key] = (spec as { default: unknown }).default
      } else {
        errors.push(`missing:${key}`)
      }
      continue
    }

    if (spec.type === 'string') {
      value[key] = raw
    } else if (spec.type === 'int') {
      const n = Number.parseInt(raw, 10)
      if (!Number.isFinite(n) || String(n) !== raw.trim()) {
        errors.push(`invalid:${key}`)
      } else {
        value[key] = n
      }
    } else {
      const b = parseBool(raw)
      if (b === undefined) errors.push(`invalid:${key}`)
      else value[key] = b
    }
  }

  if (errors.length) return { ok: false, errors }
  return { ok: true, value: value as Inferred<S> }
}
