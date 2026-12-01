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
  // typeof null === 'object' — match JS runtime, not TS wishful thinking.
  return typeof value as RuntimeKind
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
  // Weakest wins so one build still runs on the oldest supported runtime.
  let chrome: number | null = null
  let node: number | null = null
  let es: TargetProfile['es'] = 2022
  for (const p of profiles) {
    if (p.chrome != null) chrome = chrome == null ? p.chrome : Math.min(chrome, p.chrome)
    if (p.node != null) node = node == null ? p.node : Math.min(node, p.node)
    if (p.es < es) es = p.es
  }
  return { chrome, node, es }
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
  // Prefer modern exports map, then ESM module field, then CJS main.
  const imp = pkg.exports?.['.']?.import
  if (imp) return imp
  if (pkg.module) return pkg.module
  if (pkg.main) return pkg.main
  return null
}

/** True if shipped ES year cannot express top-level await (needs es2022+) */
export function needsTopLevelAwaitDownlevel(es: TargetProfile['es']): boolean {
  return es < 2022
}
