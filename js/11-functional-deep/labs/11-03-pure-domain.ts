/**
 * Lab 11-03 — pure domain pipeline (FP at the core)
 */

export type RawFinding = { id: string; severity: string; title: string }
export type Finding = { id: string; severity: 'low' | 'medium' | 'high'; title: string }

export function parseSeverity(s: string): Finding['severity'] | null {
  const v = s.toLowerCase()
  if (v === 'low' || v === 'medium' || v === 'high') return v
  return null
}

export function normalizeFinding(raw: RawFinding): Finding | null {
  const severity = parseSeverity(raw.severity)
  if (!severity) return null
  return { id: raw.id, severity, title: raw.title }
}

export function topNHigh(findings: Finding[], n: number): Finding[] {
  // Filter then slice — never mutate the input array.
  return findings.filter((f) => f.severity === 'high').slice(0, n)
}
