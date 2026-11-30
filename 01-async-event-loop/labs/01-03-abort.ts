/**
 * Lab 01-03 — AbortController
 */

/** Delay that rejects with DOMException/Error name 'AbortError' if aborted. */
export function abortableDelay(ms: number, signal?: AbortSignal): Promise<void> {
  // TODO
  throw new Error('TODO: abortableDelay')
}

/**
 * Run work(signal). If aborted before completion, reject with AbortError
 * and do not leave dangling timers (clear them).
 */
export async function withTimeout<T>(
  work: (signal: AbortSignal) => Promise<T>,
  ms: number
): Promise<T> {
  // TODO: create AbortController; abort when timer fires; clear timer on settle
  throw new Error('TODO: withTimeout')
}
