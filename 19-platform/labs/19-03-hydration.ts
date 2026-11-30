/**
 * Lab 19-03 — hydration-safe rendering helpers
 *
 * Detect patterns that cause SSR/client mismatches.
 */

/** True if this value is unsafe to render during SSR first paint */
export function isClientOnlyValue(sample: unknown): boolean {
  // Dates/functions/symbols serialize differently (or not at all) across SSR/client.
  if (sample instanceof Date) return true
  if (typeof sample === 'function') return true
  if (typeof sample === 'symbol') return true
  return false
}

/**
 * Pick a render value that matches on server and client.
 * Prefer `stable`; if missing, return `fallback` (must be serializable primitive).
 * Never return Date/function.
 */
export function hydrationSafe<T extends string | number | boolean | null>(
  stable: T | undefined,
  fallback: T
): T {
  return stable === undefined ? fallback : stable
}

/**
 * Audit props bag for common mismatch risks.
 * Flag keys whose values are Date, function, or undefined-only-on-one-side markers.
 * Return list of risky keys.
 */
export function auditPropsForHydration(props: Record<string, unknown>): string[] {
  const risky: string[] = []
  for (const [key, value] of Object.entries(props)) {
    if (isClientOnlyValue(value)) risky.push(key)
  }
  return risky
}
