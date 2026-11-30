/**
 * Lab 00-05 — iterators & generators
 */

/** Range that is iterable: for (const n of range(1, 4)) → 1,2,3 */
export function range(start: number, end: number): Iterable<number> {
  // TODO
  throw new Error('TODO: range')
}

/** Lazy map over any iterable */
export function* mapIter<T, U>(iter: Iterable<T>, fn: (v: T) => U): Generator<U> {
  // TODO
  throw new Error('TODO: mapIter')
}

/** Lazy filter */
export function* filterIter<T>(iter: Iterable<T>, pred: (v: T) => boolean): Generator<T> {
  // TODO
  throw new Error('TODO: filterIter')
}

/** Take first n values from iterable */
export function* take<T>(iter: Iterable<T>, n: number): Generator<T> {
  // TODO
  throw new Error('TODO: take')
}

/**
 * Async generator that yields pages until `fetchPage` returns null.
 * fetchPage(pageIndex) → T[] | null
 */
export async function* paginate<T>(
  fetchPage: (page: number) => Promise<T[] | null>
): AsyncGenerator<T> {
  // TODO
  throw new Error('TODO: paginate')
}
