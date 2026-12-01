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
  const results: Array<WorkerResult<R> | undefined> = new Array(tasks.length)
  let next = 0

  async function runOne(): Promise<void> {
    while (true) {
      const i = next++
      if (i >= tasks.length) return
      const task = tasks[i]!
      try {
        const value = await workerFn(task.input)
        results[i] = { id: task.id, ok: true, value }
      } catch (e) {
        // Capture per-task failure; pool keeps going.
        results[i] = {
          id: task.id,
          ok: false,
          error: e instanceof Error ? e.message : String(e)
        }
      }
    }
  }

  const workers = Array.from({ length: Math.max(1, concurrency) }, () => runOne())
  await Promise.all(workers)
  return results as Array<WorkerResult<R>>
}

/**
 * Decide if work should leave the main thread.
 * Heuristic for the lab:
 * - bytes >= 1_000_000 → true
 * - itemCount >= 10_000 → true
 * - else false
 */
export function shouldOffload(opts: { bytes?: number; itemCount?: number }): boolean {
  if ((opts.bytes ?? 0) >= 1_000_000) return true
  if ((opts.itemCount ?? 0) >= 10_000) return true
  return false
}
