/**
 * Lab 01-05 — Promise.allSettled from scratch
 */

export type Settled<T> =
  | { status: 'fulfilled'; value: T }
  | { status: 'rejected'; reason: unknown }

/** Never rejects; returns settlement descriptors in input order. */
export function allSettled<T extends readonly unknown[] | []>(
  promises: T
): Promise<{ -readonly [P in keyof T]: Settled<Awaited<T[P]>> }>
export function allSettled<T>(
  promises: Iterable<T | PromiseLike<T>>
): Promise<Array<Settled<Awaited<T>>>>
export function allSettled(
  promises: Iterable<unknown>
): Promise<Array<Settled<unknown>>> {
  // TODO: do not use Promise.allSettled
  throw new Error('TODO: allSettled')
}
