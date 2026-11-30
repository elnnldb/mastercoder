/**
 * Lab 01-05 — Promise.allSettled from scratch
 *
 * Unlike all(), this never short-circuits: every input becomes a descriptor.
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
  // Map each input to a non-rejecting promise, then wait for all of those.
  const tasks = [...promises].map((p) =>
    Promise.resolve(p).then(
      (value): Settled<unknown> => ({ status: 'fulfilled', value }),
      (reason): Settled<unknown> => ({ status: 'rejected', reason })
    )
  )
  return Promise.all(tasks)
}
