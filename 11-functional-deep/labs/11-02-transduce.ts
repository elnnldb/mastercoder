/**
 * Lab 11-02 — map/filter via reduce (transducer-ish)
 */

export type Reducer<A, T> = (acc: A, value: T) => A

export function mapR<T, U>(fn: (t: T) => U) {
  return <A>(reducer: Reducer<A, U>): Reducer<A, T> => {
    // TODO
    throw new Error('TODO: mapR')
  }
}

export function filterR<T>(pred: (t: T) => boolean) {
  return <A>(reducer: Reducer<A, T>): Reducer<A, T> => {
    // TODO
    throw new Error('TODO: filterR')
  }
}

export function transduce<T, A>(
  xf: (r: Reducer<A, T>) => Reducer<A, T>,
  reducer: Reducer<A, T>,
  init: A,
  values: T[]
): A {
  // TODO: apply xf to reducer, then reduce values
  throw new Error('TODO: transduce')
}

export const intoArray = <T>(acc: T[], v: T) => {
  acc.push(v)
  return acc
}
