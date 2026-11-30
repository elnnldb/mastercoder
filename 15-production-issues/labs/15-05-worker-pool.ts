/**
 * Lab 15-05 — off-main-thread style worker pool (simulated)
 *
 * Real Web Workers post messages; here you implement the same contract
 * with async workers so the pattern is testable in Node/jsdom.
 */

export type WorkerTask<T, R> = {
  id: string
  input: T
}

export type WorkerResult<R> =
  | { id: string; ok: true; value: R }
  | { id: string; ok: false; error: string }

/**
 * Run tasks with at most `concurrency` fake workers.
 * Each worker is: async (input) => R
 * Preserve completion aggregation by original task order in the returned array.
 * If worker throws, capture as ok:false with error message.
 */
export async function runWorkerPool<T, R>(
  tasks: Array<WorkerTask<T, R>>,
  concurrency: number,
  workerFn: (input: T) => Promise<R>
): Promise<Array<WorkerResult<R>>> {
  // TODO: reuse async-pool ideas; never throw on single task failure
  throw new Error('TODO: runWorkerPool')
}

/**
 * Decide if work should leave the main thread.
 * Heuristic for the lab:
 * - bytes >= 1_000_000 → true
 * - itemCount >= 10_000 → true
 * - else false
 */
export function shouldOffload(opts: { bytes?: number; itemCount?: number }): boolean {
  // TODO
  throw new Error('TODO: shouldOffload')
}
