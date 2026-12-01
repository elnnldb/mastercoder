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

type Band = 'PASS' | 'WARN' | 'FAIL'

/** Score bands mirror the legacy thresholds exactly. */
function bandFor(score: number): Band {
  if (score >= 80) return 'PASS'
  if (score >= 50) return 'WARN'
  return 'FAIL'
}

/** Marker + name casing differ per band (PASS uppercases the name). */
function formatLine(row: Row): string {
  const band = bandFor(row.score)
  if (band === 'PASS') return `* ${row.name.toUpperCase()} PASS(${row.score})\n`
  if (band === 'WARN') return `- ${row.name} WARN(${row.score})\n`
  return `x ${row.name} FAIL(${row.score})\n`
}

/**
 * Your refactored version — must match legacyReport output exactly.
 * Prefer extract functions: formatLine, bandFor, etc.
 */
export function report(rows: Row[]): string {
  // Skip inactive rows; concatenate the same markers the legacy path used.
  let out = 'REPORT\n'
  for (const row of rows) {
    if (!row.active) continue
    out += formatLine(row)
  }
  return out
}
