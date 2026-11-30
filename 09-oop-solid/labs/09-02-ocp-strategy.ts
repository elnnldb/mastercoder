/**
 * Lab 09-02 — Open/Closed via Strategy registry
 *
 * Adding a new severity scorer must NOT edit a central switch —
 * register a new strategy instead.
 */

export type Finding = { id: string; title: string; cvss: number }

export interface SeverityStrategy {
  readonly name: string
  score(finding: Finding): 'low' | 'medium' | 'high' | 'critical'
}

export class SeverityRegistry {
  private strategies = new Map<string, SeverityStrategy>()

  register(s: SeverityStrategy): void {
    this.strategies.set(s.name, s)
  }

  score(name: string, finding: Finding): 'low' | 'medium' | 'high' | 'critical' {
    const s = this.strategies.get(name)
    if (!s) throw new Error(`unknown strategy: ${name}`)
    return s.score(finding)
  }
}

/** CVSS bands: <4 low, <7 medium, <9 high, else critical */
export const cvssStrategy: SeverityStrategy = {
  name: 'cvss',
  score(finding) {
    if (finding.cvss < 4) return 'low'
    if (finding.cvss < 7) return 'medium'
    if (finding.cvss < 9) return 'high'
    return 'critical'
  }
}

/** Title contains "RCE" or "SQLi" → critical; else medium */
export const keywordStrategy: SeverityStrategy = {
  name: 'keyword',
  score(finding) {
    if (/RCE|SQLi/i.test(finding.title)) return 'critical'
    return 'medium'
  }
}
