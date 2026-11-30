/**
 * Lab 18-01 — semver classification & bump
 */

export type SemVer = { major: number; minor: number; patch: number }

export function parseSemver(v: string): SemVer {
  const m = /^v?(\d+)\.(\d+)\.(\d+)$/.exec(v.trim())
  if (!m) throw new Error(`invalid semver: ${v}`)
  return { major: Number(m[1]), minor: Number(m[2]), patch: Number(m[3]) }
}

export function formatSemver(v: SemVer): string {
  return `${v.major}.${v.minor}.${v.patch}`
}

export type ChangeKind = 'breaking' | 'feature' | 'fix'

/** bump according to highest-impact change in the list */
export function bump(version: string, changes: ChangeKind[]): string {
  const v = parseSemver(version)
  // Highest impact wins: breaking > feature > fix.
  if (changes.includes('breaking')) return formatSemver({ major: v.major + 1, minor: 0, patch: 0 })
  if (changes.includes('feature')) return formatSemver({ major: v.major, minor: v.minor + 1, patch: 0 })
  if (changes.includes('fix')) return formatSemver({ major: v.major, minor: v.minor, patch: v.patch + 1 })
  return formatSemver(v)
}

/**
 * Compare: -1 if a<b, 0 equal, 1 if a>b
 */
export function compare(a: string, b: string): -1 | 0 | 1 {
  const x = parseSemver(a)
  const y = parseSemver(b)
  if (x.major !== y.major) return x.major < y.major ? -1 : 1
  if (x.minor !== y.minor) return x.minor < y.minor ? -1 : 1
  if (x.patch !== y.patch) return x.patch < y.patch ? -1 : 1
  return 0
}
