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
  // Illegal transitions return the same state — no silent corruption.
  switch (action.type) {
    case 'start':
      return { status: 'loading' }
    case 'success':
      // Success only valid after a request is in flight.
      if (state.status !== 'loading') return state
      return { status: 'success', data: action.data }
    case 'error':
      if (state.status !== 'loading') return state
      return { status: 'error', error: action.error }
    case 'reset':
      return { status: 'idle' }
    default:
      return state
  }
}
