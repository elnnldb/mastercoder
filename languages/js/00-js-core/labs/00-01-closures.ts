/**
 * Lab 00-01 — Scope & closures
 *
 * Closures capture variables by reference from their lexical environment.
 * That is both the power (private state) and the classic loop trap.
 */

/** Return a function that returns successive integers starting at `start`. */
export function makeCounter(start = 0): () => number {
  // Mutable binding lives in the closure; each call advances it.
  let current = start
  return () => current++
}

/**
 * Return an array of n functions. Calling functions[i]() must return i.
 * Classic trap: do not close over a single loop variable incorrectly.
 */
export function makeIndexGetters(n: number): Array<() => number> {
  const getters: Array<() => number> = []
  // `let` gives each iteration its own binding — no var/shared-index bug.
  for (let i = 0; i < n; i++) {
    getters.push(() => i)
  }
  return getters
}

/**
 * Private bank account via closure.
 * deposit/withdraw mutate balance; getBalance reads it.
 * withdraw that would go negative must throw Error('insufficient').
 */
export function createAccount(initial: number) {
  // balance is unreachable from outside — encapsulation without classes.
  let balance = initial
  return {
    deposit(amount: number): void {
      balance += amount
    },
    withdraw(amount: number): void {
      if (amount > balance) throw new Error('insufficient')
      balance -= amount
    },
    getBalance(): number {
      return balance
    }
  }
}

/**
 * Once: first call runs fn and caches result; later calls return cached value
 * without re-running fn. (Not memoize-by-args — literally once.)
 */
export function once<T>(fn: () => T): () => T {
  let called = false
  let cached: T
  return () => {
    if (!called) {
      called = true
      cached = fn()
    }
    return cached
  }
}
