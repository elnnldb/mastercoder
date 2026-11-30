/**
 * Lab 15-02 — partial failure aggregation (archive-job style)
 */

export type TaskResult<T> =
  | { ok: true; id: string; value: T }
  | { ok: false; id: string; error: string }

export type BatchSummary<T> = {
  succeeded: Array<{ id: string; value: T }>
  failed: Array<{ id: string; error: string }>
  /** true only if every task ok */
  ok: boolean
}

/**
 * Run workers with allSettled semantics; never throw if one fails.
 * Preserve input order in succeeded/failed relative to completion grouping
 * (group by outcome; within each group keep original id order).
 */
export async function runBatch<T>(
  ids: string[],
  worker: (id: string) => Promise<T>
): Promise<BatchSummary<T>> {
  // allSettled so one failure does not abort the batch.
  const settled = await Promise.all(
    ids.map(async (id) => {
      try {
        const value = await worker(id)
        return { ok: true as const, id, value }
      } catch (e) {
        return {
          ok: false as const,
          id,
          error: e instanceof Error ? e.message : String(e)
        }
      }
    })
  )

  const succeeded: BatchSummary<T>['succeeded'] = []
  const failed: BatchSummary<T>['failed'] = []
  // Walk in original id order so grouping stays stable.
  for (const r of settled) {
    if (r.ok) succeeded.push({ id: r.id, value: r.value })
    else failed.push({ id: r.id, error: r.error })
  }
  return { succeeded, failed, ok: failed.length === 0 }
}
