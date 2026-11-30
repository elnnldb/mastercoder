/**
 * Lab 19-03 — hydration-safe rendering helpers
 *
 * Detect patterns that cause SSR/client mismatches.
 */

/** True if this value is unsafe to render during SSR first paint */
export function isClientOnlyValue(sample: unknown): boolean {
  // TODO: true for typeof window !== 'undefined' gated values are not passed here —
  // flag Date instances, functions, and symbols as unsafe to serialize into HTML text
  throw new Error('TODO: isClientOnlyValue')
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
  // TODO
  throw new Error('TODO: hydrationSafe')
}

/**
 * Audit props bag for common mismatch risks.
 * Flag keys whose values are Date, function, or undefined-only-on-one-side markers.
 * Return list of risky keys.
 */
export function auditPropsForHydration(props: Record<string, unknown>): string[] {
  // TODO
  throw new Error('TODO: auditPropsForHydration')
}
