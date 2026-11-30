import { describe, expect, it } from 'vitest'
import { countLinesWithPrefix, linesFromChunks } from './15-07-stream-lines'

async function* gen(...parts: string[]) {
  for (const p of parts) yield p
}

describe('15-07 stream lines', () => {
  it('reassembles split lines', async () => {
    const out: string[] = []
    for await (const line of linesFromChunks(gen('hel', 'lo\nwor', 'ld\n'))) {
      out.push(line)
    }
    expect(out).toEqual(['hello', 'world'])
  })

  it('emits last partial line', async () => {
    const out: string[] = []
    for await (const line of linesFromChunks(gen('a\nb'))) {
      out.push(line)
    }
    expect(out).toEqual(['a', 'b'])
  })

  it('countLinesWithPrefix', async () => {
    await expect(
      countLinesWithPrefix(gen('ERR x\nOK\nERR y\n'), 'ERR')
    ).resolves.toBe(2)
  })
})
