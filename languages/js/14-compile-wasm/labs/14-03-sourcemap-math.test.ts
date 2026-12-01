import { describe, expect, it } from 'vitest'
import { originalPositionFor, type Segment } from './14-03-sourcemap-math'

describe('14-03 sourcemap math', () => {
  const segments: Segment[] = [
    { generatedLine: 0, generatedColumn: 0, sourceLine: 10, sourceColumn: 0, source: 'a.ts' },
    { generatedLine: 0, generatedColumn: 5, sourceLine: 10, sourceColumn: 5, source: 'a.ts' },
    { generatedLine: 1, generatedColumn: 0, sourceLine: 11, sourceColumn: 0, source: 'a.ts' }
  ]

  it('maps columns on same line', () => {
    expect(originalPositionFor(segments, 0, 0)).toEqual({
      source: 'a.ts',
      line: 10,
      column: 0
    })
    expect(originalPositionFor(segments, 0, 7)).toEqual({
      source: 'a.ts',
      line: 10,
      column: 5
    })
  })

  it('maps next line', () => {
    expect(originalPositionFor(segments, 1, 2)).toEqual({
      source: 'a.ts',
      line: 11,
      column: 0
    })
  })

  it('null when no line', () => {
    expect(originalPositionFor(segments, 9, 0)).toBeNull()
  })
})
