/**
 * Lab 15-07 — streaming line parse (don't load multi‑MB into one string)
 */

/**
 * Split a chunk stream into lines. Handle:
 * - chunks that split mid-line
 * - \\n and \\r\\n
 * - trailing last line without newline at end of stream
 */
export async function* linesFromChunks(
  chunks: AsyncIterable<string>
): AsyncGenerator<string> {
  // TODO
  throw new Error('TODO: 15-07 linesFromChunks')
}

/** Count non-empty lines matching prefix (streaming — O(1) memory beyond buffer) */
export async function countLinesWithPrefix(
  chunks: AsyncIterable<string>,
  prefix: string
): Promise<number> {
  // TODO
  throw new Error('TODO: 15-07 countLinesWithPrefix')
}
