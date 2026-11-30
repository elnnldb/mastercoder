/**
 * Lab 14-01 — think like the compiler
 *
 * Implement helpers that mirror what emit/bundlers care about.
 */

/** Downlevel-ish: strip types mentally — return runtime typeof for a TS value shape */
export type RuntimeKind = 'string' | 'number' | 'boolean' | 'object' | 'function' | 'undefined' | 'bigint' | 'symbol'

export function runtimeKind(value: unknown): RuntimeKind {
  // TODO: use typeof; typeof null === 'object' is correct JS — return 'object'
  throw new Error('TODO: runtimeKind')
}

/**
 * Feature detect: can we use top-level await / es modules in this realm?
 * Return a small capability object. In vitest/node this should be truthful enough.
 */
export function detectCapabilities(): {
  esm: boolean
  bigInt: boolean
  abortController: boolean
} {
  // TODO
  throw new Error('TODO: detectCapabilities')
}

/**
 * Resolve package entry style:
 * - if pkg.exports['.'].import exists → that
 * - else pkg.module
 * - else pkg.main
 */
export function resolveEntry(pkg: {
  main?: string
  module?: string
  exports?: { '.'?: { import?: string; require?: string } }
}): string | null {
  // TODO
  throw new Error('TODO: resolveEntry')
}
