/**
 * Lab 17-03 — dependency policy (supply chain hygiene)
 */

export type Dep = {
  name: string
  version: string
  scripts?: { postinstall?: string; install?: string; preinstall?: string }
}

export type Policy = {
  /** package names banned */
  deny: string[]
  /** if true, any install script fails policy */
  denyInstallScripts: boolean
  /** allow only these name prefixes e.g. '@company/' */
  allowScopes?: string[]
}

export type Violation = { name: string; reason: string }

/**
 * Check deps against policy. Return violations (empty = ok).
 */
export function auditDeps(deps: Dep[], policy: Policy): Violation[] {
  // TODO
  throw new Error('TODO: auditDeps')
}

/** Semver major from '1.2.3' | '^1.2.3' | '~1.2.3' | 'v1.2.3' → number | null */
export function majorVersion(range: string): number | null {
  // TODO
  throw new Error('TODO: majorVersion')
}

/** True if locked major differs from previous major (breaking bump alert) */
export function isMajorBump(prev: string, next: string): boolean {
  // TODO
  throw new Error('TODO: isMajorBump')
}
