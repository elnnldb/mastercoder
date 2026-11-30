import { describe, expect, it } from 'vitest'
import { legacyReport, report, type Row } from './12-02-refactor'

const rows: Row[] = [
  { name: 'ada', score: 95, active: true },
  { name: 'bob', score: 60, active: true },
  { name: 'cy', score: 20, active: true },
  { name: 'dot', score: 99, active: false }
]

describe('12-02 refactor', () => {
  it('report matches legacy behavior', () => {
    expect(report(rows)).toBe(legacyReport(rows))
    expect(report(rows)).toBe(
      'REPORT\n* ADA PASS(95)\n- bob WARN(60)\nx cy FAIL(20)\n'
    )
  })
})
