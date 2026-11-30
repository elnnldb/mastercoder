/**
 * Lab 15-03 — idempotent retry with exponential backoff + jitter bound
 *
 * Production: flaky APIs, 429s, transient network.
 */

export type RetryOptions = {
  retries: number
  baseMs: number
  /** return true if error is retryable */
  shouldRetry: (err: unknown, attempt: number) => boolean
  /** injectable sleep for tests */
  sleep?: (ms: number) => Promise<void>
  /** injectable rng 0..1 for jitter */
  random?: () => number
}

/**
 * delay for attempt (0-based) = baseMs * 2^attempt * (0.5 + 0.5*random())
 * i.e. full jitter between 50% and 100% of exponential delay
 */
export function backoffMs(
  attempt: number,
  baseMs: number,
  random: () => number
): number {
  // TODO
  throw new Error('TODO: backoffMs')
}

/**
 * Call fn; on failure retry while shouldRetry and attempts remain.
 * Attempt 0 is the first call. Total calls <= retries + 1.
 */
export async function withRetry<T>(fn: () => Promise<T>, opts: RetryOptions): Promise<T> {
  // TODO
  throw new Error('TODO: withRetry')
}
