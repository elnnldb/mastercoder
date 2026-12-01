/**
 * Lab 11-02 — map/filter via reduce (transducer-ish)
 */

export type Reducer<A, T> = (acc: A, value: T) => A

export function mapR<T, U>(fn: (t: T) => U) {
  return <A>(reducer: Reducer<A, U>): Reducer<A, T> => {
    // Transform the value before the downstream reducer sees it.
    return (acc, value) => reducer(acc, fn(value))
  }
}

export function filterR<T>(pred: (t: T) => boolean) {
  return <A>(reducer: Reducer<A, T>): Reducer<A, T> => {
    // Skip values that fail the predicate — one pass, no intermediate arrays.
    return (acc, value) => (pred(value) ? reducer(acc, value) : acc)
  }
}

export function transduce<T, A>(
  xf: (r: Reducer<A, T>) => Reducer<A, T>,
  reducer: Reducer<A, T>,
  init: A,
  values: T[]
): A {
  const step = xf(reducer)
  return values.reduce(step, init)
}

export const intoArray = <T>(acc: T[], v: T) => {
  acc.push(v)
  return acc
}
