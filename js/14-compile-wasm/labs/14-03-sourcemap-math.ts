/**
 * Lab 14-03 — source map VLQ awareness (simplified)
 *
 * Real source maps use VLQ; here you implement a tiny subset:
 * map a generated (line, column) through a list of segments.
 */

export type Segment = {
  generatedLine: number // 0-based
  generatedColumn: number
  sourceLine: number
  sourceColumn: number
  source: string
}

/**
 * Find the segment that covers `genLine`/`genColumn`:
 * same generatedLine, greatest generatedColumn <= genColumn.
 * Return { source, line, column } or null.
 */
export function originalPositionFor(
  segments: Segment[],
  genLine: number,
  genColumn: number
): { source: string; line: number; column: number } | null {
  // Same-line, last mapping whose generated column is still <= query.
  let best: Segment | null = null
  for (const seg of segments) {
    if (seg.generatedLine !== genLine) continue
    if (seg.generatedColumn > genColumn) continue
    if (!best || seg.generatedColumn > best.generatedColumn) best = seg
  }
  if (!best) return null
  return { source: best.source, line: best.sourceLine, column: best.sourceColumn }
}
