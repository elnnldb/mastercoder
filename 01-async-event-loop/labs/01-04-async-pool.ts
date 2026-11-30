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
  // TODO
  throw new Error('TODO: asyncPool')
}
