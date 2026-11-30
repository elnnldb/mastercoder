/**
 * Lab 00-01 — Scope & closures
 *
 * Implement without looking up solutions first. Predict, then verify.
 */

/** Return a function that returns successive integers starting at `start`. */
export function makeCounter(start = 0): () => number {
  // TODO
  throw new Error('TODO: makeCounter')
}

/**
 * Return an array of n functions. Calling functions[i]() must return i.
 * Classic trap: do not close over a single loop variable incorrectly.
 */
export function makeIndexGetters(n: number): Array<() => number> {
  // TODO
  throw new Error('TODO: makeIndexGetters')
}

/**
 * Private bank account via closure.
 * deposit/withdraw mutate balance; getBalance reads it.
 * withdraw that would go negative must throw Error('insufficient').
 */
export function createAccount(initial: number) {
  // TODO
  throw new Error('TODO: createAccount')
  return {
    deposit(_amount: number): void {},
    withdraw(_amount: number): void {},
    getBalance(): number {
      return 0
    }
  }
}

/**
 * Once: first call runs fn and caches result; later calls return cached value
 * without re-running fn. (Not memoize-by-args — literally once.)
 */
export function once<T>(fn: () => T): () => T {
  // TODO
  throw new Error('TODO: once')
}
