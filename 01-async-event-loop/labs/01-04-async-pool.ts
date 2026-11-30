/**
 * Lab 01-04 — concurrency-limited async pool
 *
 * Process `items` with `worker`, at most `concurrency` in flight.
 * Preserve result order matching input order.
 */

export async function asyncPool<T, R>(
  items: T[],
  concurrency: number,
  worker: (item: T, index: number) => Promise<R>
): Promise<R[]> {
  const results: R[] = new Array(items.length)
  let next = 0

  // Each runner pulls the next index until the queue is empty.
  async function runWorker(): Promise<void> {
    while (next < items.length) {
      const i = next++
      results[i] = await worker(items[i] as T, i)
    }
  }

  const poolSize = Math.min(Math.max(concurrency, 1), items.length || 1)
  const runners = Array.from({ length: items.length === 0 ? 0 : poolSize }, () => runWorker())
  await Promise.all(runners)
  return results
}
