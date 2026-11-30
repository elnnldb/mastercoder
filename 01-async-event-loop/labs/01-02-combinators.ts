/**
 * Lab 01-02 — promise combinators from scratch (no Promise.all / race / any)
 */

/** Resolve when all settle fulfilled; reject on first rejection (like Promise.all). */
export function all<T extends readonly unknown[] | []>(
  promises: T
): Promise<{ -readonly [P in keyof T]: Awaited<T[P]> }>
export function all<T>(promises: Iterable<T | PromiseLike<T>>): Promise<Awaited<T>[]>
export function all(promises: Iterable<unknown>): Promise<unknown[]> {
  // TODO
  throw new Error('TODO: all')
}

/** First settled win — fulfillment or rejection (like Promise.race). */
export function race<T>(promises: Iterable<T | PromiseLike<T>>): Promise<Awaited<T>> {
  // TODO
  throw new Error('TODO: race')
}

/** First fulfillment wins; reject only if all reject (like Promise.any). */
export function any<T>(promises: Iterable<T | PromiseLike<T>>): Promise<Awaited<T>> {
  // TODO
  throw new Error('TODO: any')
}
