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
  // TODO
  throw new Error('TODO: createStaleSafeLoader')
  return {
    async load(_key: string): Promise<void> {},
    getState(): LoadState<T> {
      return { status: 'idle' }
    }
  }
}
