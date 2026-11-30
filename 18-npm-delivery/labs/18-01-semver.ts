/**
 * Lab 18-01 — semver classification & bump
 */

export type SemVer = { major: number; minor: number; patch: number }

export function parseSemver(v: string): SemVer {
  // TODO: accept '1.2.3' or 'v1.2.3'; throw on invalid
  throw new Error('TODO: parseSemver')
}

export function formatSemver(v: SemVer): string {
  return `${v.major}.${v.minor}.${v.patch}`
}

export type ChangeKind = 'breaking' | 'feature' | 'fix'

/** bump according to highest-impact change in the list */
export function bump(version: string, changes: ChangeKind[]): string {
  // TODO
  throw new Error('TODO: bump')
}

/**
 * Compare: -1 if a<b, 0 equal, 1 if a>b
 */
export function compare(a: string, b: string): -1 | 0 | 1 {
  // TODO
  throw new Error('TODO: compare')
}
