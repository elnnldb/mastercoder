/**
 * Lab 00-04 — coercion & equality
 */

/** Strict deep equality for JSON-like values (no functions, no cycles). */
export function deepEqual(a: unknown, b: unknown): boolean {
  // TODO: handle primitives, null, arrays, plain objects. Use Object.is for numbers.
  throw new Error('TODO: deepEqual')
}

/**
 * ToNumber that matches JS Number() for strings/bools/null/undefined,
 * but returns null for objects/symbols/bigint (refuse silent object coercion).
 */
export function toFiniteNumber(value: unknown): number | null {
  // TODO
  throw new Error('TODO: toFiniteNumber')
}

/** Truthy in boolean context? Same as `!!value` but implement without `!!` or Boolean(). */
export function isTruthy(value: unknown): boolean {
  // TODO: implement the ECMAScript truthiness table explicitly
  throw new Error('TODO: isTruthy')
}
