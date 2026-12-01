/**
 * Lab 05-03 — external store (useSyncExternalStore shape)
 */

type Listener = () => void

export type Store<T> = {
  getState: () => T
  setState: (next: T | ((prev: T) => T)) => void
  subscribe: (fn: Listener) => () => void
}

export function createStore<T>(initial: T): Store<T> {
  let state = initial
  const listeners = new Set<Listener>()

  return {
    getState: () => state,
    setState: (next) => {
      // Support both value and updater-fn forms (React setState style).
      state = typeof next === 'function' ? (next as (prev: T) => T)(state) : next
      for (const fn of listeners) fn()
    },
    subscribe: (fn) => {
      listeners.add(fn)
      return () => {
        listeners.delete(fn)
      }
    }
  }
}

/**
 * Subscribe and expose getSnapshot — same contract React's
 * useSyncExternalStore expects from an external store.
 */
export function readWithSubscription<T>(
  store: Store<T>,
  onChange: () => void
): { getSnapshot: () => T; unsubscribe: () => void } {
  const unsubscribe = store.subscribe(onChange)
  return {
    getSnapshot: () => store.getState(),
    unsubscribe
  }
}
