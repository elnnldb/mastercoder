/**
 * Lab 02-02 — Result helpers
 *
 * Explicit ok/err avoids thrown exceptions for expected failure paths and
 * keeps error types visible in the signature.
 */

export type Result<T, E = string> = { ok: true; value: T } | { ok: false; error: E }

export function ok<T>(value: T): Result<T, never> {
  return { ok: true, value }
}

export function err<E>(error: E): Result<never, E> {
  return { ok: false, error }
}

export function map<T, U, E>(r: Result<T, E>, fn: (v: T) => U): Result<U, E> {
  return r.ok ? ok(fn(r.value)) : r
}

export function flatMap<T, U, E>(r: Result<T, E>, fn: (v: T) => Result<U, E>): Result<U, E> {
  // Bind: only call fn on success; errors short-circuit.
  return r.ok ? fn(r.value) : r
}

export function mapErr<T, E, F>(r: Result<T, E>, fn: (e: E) => F): Result<T, F> {
  return r.ok ? r : err(fn(r.error))
}

export function unwrapOr<T, E>(r: Result<T, E>, fallback: T): T {
  return r.ok ? r.value : fallback
}

/** Parse positive int from string */
export function parsePositiveInt(s: string): Result<number, string> {
  const n = Number(s)
  // Positive integer only — rejects NaN, floats, zero, negatives.
  if (!Number.isInteger(n) || n <= 0) return err('invalid positive int')
  return ok(n)
}
