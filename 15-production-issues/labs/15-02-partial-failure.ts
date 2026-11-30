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
  // TODO
  throw new Error('TODO: runBatch')
}
