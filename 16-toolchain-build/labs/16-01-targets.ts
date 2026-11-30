/**
 * Lab 16-01 — compile target negotiation
 */

export type Target = 'es2019' | 'es2020' | 'es2022' | 'node18' | 'node20' | 'chrome110'

const RANK: Record<Target, number> = {
  es2019: 1,
  es2020: 2,
  node18: 2,
  es2022: 3,
  node20: 3,
  chrome110: 3
}

/** Return the lowest-capability target (most compatible) from a list */
export function weakestTarget(targets: Target[]): Target {
  // TODO
  throw new Error('TODO: weakestTarget')
}

/**
 * Features available if compiled target rank >= need:
 * - optionalChaining needs es2020+
 * - topLevelAwait needs es2022+ / node20 / chrome110
 * - nullishCoalescing needs es2020+
 */
export function supportsFeature(
  target: Target,
  feature: 'optionalChaining' | 'nullishCoalescing' | 'topLevelAwait'
): boolean {
  // TODO
  throw new Error('TODO: supportsFeature')
}

/**
 * Decide if we must polyfill for `runtime` given `shippedTarget`.
 * If shippedTarget is weaker than runtime needs for feature, polyfill=true.
 * Simplified: polyfill topLevelAwait when target cannot support it.
 */
export function needsPolyfill(
  shippedTarget: Target,
  feature: 'optionalChaining' | 'nullishCoalescing' | 'topLevelAwait'
): boolean {
  // TODO
  throw new Error('TODO: needsPolyfill')
}

export { RANK }
