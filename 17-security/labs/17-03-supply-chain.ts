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
  const violations: Violation[] = []
  const deny = new Set(policy.deny)

  for (const dep of deps) {
    // One violation per dep — first matching rule wins for a clear audit list.
    if (deny.has(dep.name)) {
      violations.push({ name: dep.name, reason: 'denied package' })
      continue
    }
    if (
      policy.denyInstallScripts &&
      (dep.scripts?.postinstall || dep.scripts?.install || dep.scripts?.preinstall)
    ) {
      violations.push({ name: dep.name, reason: 'install script not allowed' })
      continue
    }
    if (policy.allowScopes?.length) {
      const allowed = policy.allowScopes.some((prefix) => dep.name.startsWith(prefix))
      if (!allowed) {
        violations.push({ name: dep.name, reason: 'outside allowScopes' })
      }
    }
  }
  return violations
}

/** Semver major from '1.2.3' | '^1.2.3' | '~1.2.3' | 'v1.2.3' → number | null */
export function majorVersion(range: string): number | null {
  const m = /^[\^~vV]?(\d+)/.exec(range.trim())
  return m ? Number(m[1]) : null
}

/** True if locked major differs from previous major (breaking bump alert) */
export function isMajorBump(prev: string, next: string): boolean {
  const a = majorVersion(prev)
  const b = majorVersion(next)
  if (a == null || b == null) return false
  return b !== a
}
