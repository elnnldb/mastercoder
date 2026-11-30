/**
 * Lab 01-02 — promise combinators from scratch (no Promise.all / race / any)
 *
 * Building these clarifies settlement races vs "wait for all" semantics.
 */

/** Resolve when all settle fulfilled; reject on first rejection (like Promise.all). */
export function all<T extends readonly unknown[] | []>(
  promises: T
): Promise<{ -readonly [P in keyof T]: Awaited<T[P]> }>
export function all<T>(promises: Iterable<T | PromiseLike<T>>): Promise<Awaited<T>[]>
export function all(promises: Iterable<unknown>): Promise<unknown[]> {
  const list = [...promises]
  return new Promise((resolve, reject) => {
    if (list.length === 0) {
      resolve([])
      return
    }
    const results: unknown[] = new Array(list.length)
    let remaining = list.length
    list.forEach((p, i) => {
      Promise.resolve(p).then(
        (value) => {
          results[i] = value
          remaining--
          if (remaining === 0) resolve(results)
        },
        // First rejection wins; later settlements are ignored by the Promise.
        reject
      )
    })
  })
}

/** First settled win — fulfillment or rejection (like Promise.race). */
export function race<T>(promises: Iterable<T | PromiseLike<T>>): Promise<Awaited<T>> {
  return new Promise((resolve, reject) => {
    for (const p of promises) {
      Promise.resolve(p).then(
        (v) => resolve(v as Awaited<T>),
        reject
      )
    }
  })
}

/** First fulfillment wins; reject only if all reject (like Promise.any). */
export function any<T>(promises: Iterable<T | PromiseLike<T>>): Promise<Awaited<T>> {
  return new Promise((resolve, reject) => {
    const list = [...promises]
    if (list.length === 0) {
      reject(new AggregateError([], 'All promises were rejected'))
      return
    }
    const errors: unknown[] = new Array(list.length)
    let rejected = 0
    list.forEach((p, i) => {
      Promise.resolve(p).then(
        (v) => resolve(v as Awaited<T>),
        (err) => {
          errors[i] = err
          rejected++
          if (rejected === list.length) {
            reject(new AggregateError(errors, 'All promises were rejected'))
          }
        }
      )
    })
  })
}
