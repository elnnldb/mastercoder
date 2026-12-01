/**
 * Lab 00-05 — iterators & generators
 *
 * Generators are lazy: work happens only when the consumer pulls next().
 * Compose map/filter/take without allocating intermediate arrays.
 */

/** Range that is iterable: for (const n of range(1, 4)) → 1,2,3 */
export function range(start: number, end: number): Iterable<number> {
  return {
    *[Symbol.iterator]() {
      for (let i = start; i < end; i++) yield i
    }
  }
}

/** Lazy map over any iterable */
export function* mapIter<T, U>(iter: Iterable<T>, fn: (v: T) => U): Generator<U> {
  for (const v of iter) yield fn(v)
}

/** Lazy filter */
export function* filterIter<T>(iter: Iterable<T>, pred: (v: T) => boolean): Generator<T> {
  for (const v of iter) {
    if (pred(v)) yield v
  }
}

/** Take first n values from iterable */
export function* take<T>(iter: Iterable<T>, n: number): Generator<T> {
  let count = 0
  for (const v of iter) {
    if (count >= n) return
    yield v
    count++
  }
}

/**
 * Async generator that yields pages until `fetchPage` returns null.
 * fetchPage(pageIndex) → T[] | null
 */
export async function* paginate<T>(
  fetchPage: (page: number) => Promise<T[] | null>
): AsyncGenerator<T> {
  let page = 0
  for (;;) {
    const items = await fetchPage(page)
    if (items === null) return
    for (const item of items) yield item
    page++
  }
}
