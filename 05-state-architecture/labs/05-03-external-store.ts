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
  // TODO: getState, setState (support updater fn), subscribe → unsubscribe
  // setState must notify listeners
  throw new Error('TODO: 05-03 createStore')
}

/**
 * Subscribe and expose getSnapshot — same contract React's
 * useSyncExternalStore expects from an external store.
 */
export function readWithSubscription<T>(
  store: Store<T>,
  onChange: () => void
): { getSnapshot: () => T; unsubscribe: () => void } {
  // TODO
  throw new Error('TODO: 05-03 readWithSubscription')
}
