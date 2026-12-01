/**
 * Lab 00-04 — coercion & equality
 *
 * Prefer Object.is / explicit checks over ==. Know the truthiness table
 * so you do not rely on accidental ToBoolean conversions.
 */

/** Strict deep equality for JSON-like values (no functions, no cycles). */
export function deepEqual(a: unknown, b: unknown): boolean {
  // Object.is: NaN===NaN, and distinguishes +0/-0.
  if (Object.is(a, b)) return true
  if (typeof a !== typeof b) return false
  if (a === null || b === null) return false
  if (typeof a !== 'object' || typeof b !== 'object') return false

  const aIsArr = Array.isArray(a)
  const bIsArr = Array.isArray(b)
  // Array vs plain object with numeric keys must not compare equal.
  if (aIsArr !== bIsArr) return false

  if (aIsArr && bIsArr) {
    if (a.length !== b.length) return false
    return a.every((v, i) => deepEqual(v, b[i]))
  }

  const aKeys = Object.keys(a as object)
  const bKeys = Object.keys(b as object)
  if (aKeys.length !== bKeys.length) return false
  const bRec = b as Record<string, unknown>
  return aKeys.every(
    (k) => Object.prototype.hasOwnProperty.call(bRec, k) && deepEqual((a as Record<string, unknown>)[k], bRec[k])
  )
}

/**
 * Coerce to a finite number, or null if not usable.
 * - strings / bools / null → like Number(...) when the result is finite
 * - undefined → null (unlike Number(undefined) which is NaN)
 * - Infinity / NaN → null
 * - objects / symbols / bigint → null (refuse silent object coercion)
 */
export function toFiniteNumber(value: unknown): number | null {
  if (value === undefined) return null
  if (typeof value === 'symbol' || typeof value === 'bigint') return null
  // Refuse object ToPrimitive — `{}` → NaN, but we want an explicit null.
  if (typeof value === 'object' && value !== null) return null
  if (typeof value === 'number') return Number.isFinite(value) ? value : null
  // string | boolean | null
  const n = Number(value)
  return Number.isFinite(n) ? n : null
}

/** Truthy in boolean context? Same as `!!value` but implement without `!!` or Boolean(). */
export function isTruthy(value: unknown): boolean {
  // ECMAScript falsy set: undefined, null, false, ±0, 0n, '', NaN.
  if (value === null || value === undefined) return false
  if (typeof value === 'boolean') return value
  if (typeof value === 'number') return value !== 0 && !Number.isNaN(value)
  if (typeof value === 'bigint') return value !== 0n
  if (typeof value === 'string') return value.length > 0
  // objects, arrays, symbols, functions are always truthy
  return true
}
