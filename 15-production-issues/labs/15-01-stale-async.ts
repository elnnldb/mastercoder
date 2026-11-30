/**
 * Lab 15-01 — production stale-response guard
 *
 * Classic bug: user switches scanId quickly; slow response overwrites newer UI.
 */

export type LoadState<T> =
  | { status: 'idle' }
  | { status: 'loading'; requestId: number }
  | { status: 'success'; requestId: number; data: T }
  | { status: 'error'; requestId: number; error: string }

/**
 * Create a loader that ignores outdated responses.
 * - each load() bumps requestId
 * - only the latest requestId may transition to success/error
 * - getState() returns current state
 */
export function createStaleSafeLoader<T>(fetchFn: (key: string) => Promise<T>) {
  let latestId = 0
  let state: LoadState<T> = { status: 'idle' }

  return {
    async load(key: string): Promise<void> {
      // Bump id first so older in-flight work becomes stale immediately.
      const requestId = ++latestId
      state = { status: 'loading', requestId }
      try {
        const data = await fetchFn(key)
        if (requestId !== latestId) return // ignore stale success
        state = { status: 'success', requestId, data }
      } catch (e) {
        if (requestId !== latestId) return // ignore stale error
        state = {
          status: 'error',
          requestId,
          error: e instanceof Error ? e.message : String(e)
        }
      }
    },
    getState(): LoadState<T> {
      return state
    }
  }
}
