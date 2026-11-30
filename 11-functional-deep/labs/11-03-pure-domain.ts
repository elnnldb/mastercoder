/**
 * Lab 11-03 — pure domain pipeline (FP at the core)
 */

export type RawFinding = { id: string; severity: string; title: string }
export type Finding = { id: string; severity: 'low' | 'medium' | 'high'; title: string }

export function parseSeverity(s: string): Finding['severity'] | null {
  // TODO: accept low|medium|high case-insensitive; else null
  throw new Error('TODO: parseSeverity')
}

export function normalizeFinding(raw: RawFinding): Finding | null {
  // TODO
  throw new Error('TODO: normalizeFinding')
}

export function topNHigh(findings: Finding[], n: number): Finding[] {
  // TODO: filter high, stable order preserved, take n — pure, no mutate input
  throw new Error('TODO: topNHigh')
}
