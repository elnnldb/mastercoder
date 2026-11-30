/**
 * Lab 12-02 — refactor smell → clean
 *
 * Start from legacyReport (keep behavior). Extract helpers.
 * Tests lock behavior — refactor until structure is clean.
 */

export type Row = { name: string; score: number; active: boolean }

/** Legacy: nested conditionals + string concat. Refactor; keep output identical. */
export function legacyReport(rows: Row[]): string {
  let out = 'REPORT\n'
  for (let i = 0; i < rows.length; i++) {
    const r = rows[i]!
    if (r.active === true) {
      if (r.score >= 80) {
        out = out + '* ' + r.name.toUpperCase() + ' PASS(' + String(r.score) + ')\n'
      } else {
        if (r.score >= 50) {
          out = out + '- ' + r.name + ' WARN(' + String(r.score) + ')\n'
        } else {
          out = out + 'x ' + r.name + ' FAIL(' + String(r.score) + ')\n'
        }
      }
    }
  }
  return out
}

/**
 * Your refactored version — must match legacyReport output exactly.
 * Prefer extract functions: formatLine, bandFor, etc.
 */
export function report(rows: Row[]): string {
  // TODO: reimplement cleanly (may call helpers). Must === legacyReport(rows)
  throw new Error('TODO: report')
}
