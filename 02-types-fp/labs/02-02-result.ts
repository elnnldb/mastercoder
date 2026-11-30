/**
 * Lab 02-02 — Result helpers
 */

export type Result<T, E = string> = { ok: true; value: T } | { ok: false; error: E }

export function ok<T>(value: T): Result<T, never> {
  return { ok: true, value }
}

export function err<E>(error: E): Result<never, E> {
  return { ok: false, error }
}

export function map<T, U, E>(r: Result<T, E>, fn: (v: T) => U): Result<U, E> {
  // TODO
  throw new Error('TODO: map')
}

export function flatMap<T, U, E>(r: Result<T, E>, fn: (v: T) => Result<U, E>): Result<U, E> {
  // TODO
  throw new Error('TODO: flatMap')
}

export function mapErr<T, E, F>(r: Result<T, E>, fn: (e: E) => F): Result<T, F> {
  // TODO
  throw new Error('TODO: mapErr')
}

export function unwrapOr<T, E>(r: Result<T, E>, fallback: T): T {
  // TODO
  throw new Error('TODO: unwrapOr')
}

/** Parse positive int from string */
export function parsePositiveInt(s: string): Result<number, string> {
  // TODO
  throw new Error('TODO: parsePositiveInt')
}
