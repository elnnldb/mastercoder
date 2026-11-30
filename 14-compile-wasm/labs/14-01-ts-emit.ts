/**
 * Lab 14-01 — think like the compiler / package entry
 */

export type RuntimeKind =
  | 'string'
  | 'number'
  | 'boolean'
  | 'object'
  | 'function'
  | 'undefined'
  | 'bigint'
  | 'symbol'

export function runtimeKind(value: unknown): RuntimeKind {
  // TODO: use typeof; typeof null === 'object'
  throw new Error('TODO: runtimeKind')
}

export type TargetProfile = {
  /** minimum chrome major, or null if not a browser target */
  chrome: number | null
  /** minimum node major, or null if not a node target */
  node: number | null
  es: 2019 | 2020 | 2022
}

/**
 * Negotiate a ship target from requested profiles — pick the WEAKEST es year
 * and the LOWEST chrome/node majors among non-null entries.
 */
export function negotiateTarget(profiles: TargetProfile[]): TargetProfile {
  // TODO
  throw new Error('TODO: negotiateTarget')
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

/** True if shipped ES year cannot express top-level await (needs es2022+) */
export function needsTopLevelAwaitDownlevel(es: TargetProfile['es']): boolean {
  // TODO
  throw new Error('TODO: needsTopLevelAwaitDownlevel')
}
