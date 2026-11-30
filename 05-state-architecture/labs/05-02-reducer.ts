/**
 * Lab 05-02 — discriminated union state machine via reducer
 */

export type FetchState<T> =
  | { status: 'idle' }
  | { status: 'loading' }
  | { status: 'success'; data: T }
  | { status: 'error'; error: string }

export type FetchAction<T> =
  | { type: 'start' }
  | { type: 'success'; data: T }
  | { type: 'error'; error: string }
  | { type: 'reset' }

export function fetchReducer<T>(
  state: FetchState<T>,
  action: FetchAction<T>
): FetchState<T> {
  // TODO: enforce sensible transitions (e.g. success only from loading)
  throw new Error('TODO: fetchReducer')
}
