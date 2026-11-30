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
  // TODO: register / get / score using registered strategy by name
  register(_s: SeverityStrategy): void {
    throw new Error('TODO: register')
  }

  score(_name: string, _finding: Finding): 'low' | 'medium' | 'high' | 'critical' {
    throw new Error('TODO: score')
  }
}

/** CVSS bands: <4 low, <7 medium, <9 high, else critical */
export const cvssStrategy: SeverityStrategy = {
  name: 'cvss',
  score(finding) {
    // TODO
    throw new Error('TODO: cvssStrategy')
  }
}

/** Title contains "RCE" or "SQLi" → critical; else medium */
export const keywordStrategy: SeverityStrategy = {
  name: 'keyword',
  score(finding) {
    // TODO
    throw new Error('TODO: keywordStrategy')
  }
}
