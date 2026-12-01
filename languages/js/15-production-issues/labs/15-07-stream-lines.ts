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
  let buf = ''
  for await (const chunk of chunks) {
    buf += chunk
    // Emit complete lines; keep the partial tail in the buffer.
    let nl: number
    while ((nl = buf.indexOf('\n')) !== -1) {
      let line = buf.slice(0, nl)
      buf = buf.slice(nl + 1)
      if (line.endsWith('\r')) line = line.slice(0, -1)
      yield line
    }
  }
  // Trailing content without a final newline still counts as a line.
  if (buf.length > 0) yield buf
}

/** Count non-empty lines matching prefix (streaming — O(1) memory beyond buffer) */
export async function countLinesWithPrefix(
  chunks: AsyncIterable<string>,
  prefix: string
): Promise<number> {
  let count = 0
  for await (const line of linesFromChunks(chunks)) {
    if (line.startsWith(prefix)) count++
  }
  return count
}
