/**
 * Lab 17-02 — safe merge against prototype pollution
 *
 * Deep-assign own enumerable props from source → target clone.
 * NEVER copy keys: __proto__, prototype, constructor
 * Do not mutate inputs; return new object.
 */

const BLOCKED = new Set(['__proto__', 'prototype', 'constructor'])

export function isSafeKey(key: string): boolean {
  return !BLOCKED.has(key)
}

export function safeDeepMerge<T extends Record<string, unknown>>(
  target: T,
  source: Record<string, unknown>
): T {
  // Clone first so callers' objects stay untouched.
  const out: Record<string, unknown> = { ...target }

  for (const [key, value] of Object.entries(source)) {
    if (!isSafeKey(key)) continue // block prototype pollution vectors
    const existing = out[key]
    if (
      value !== null &&
      typeof value === 'object' &&
      !Array.isArray(value) &&
      existing !== null &&
      typeof existing === 'object' &&
      !Array.isArray(existing)
    ) {
      out[key] = safeDeepMerge(
        existing as Record<string, unknown>,
        value as Record<string, unknown>
      )
    } else {
      out[key] = value
    }
  }

  return out as T
}

export { BLOCKED }
