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
  // Full jitter: 50–100% of the exponential slot to avoid thundering herds.
  return baseMs * 2 ** attempt * (0.5 + 0.5 * random())
}

/**
 * Call fn; on failure retry while shouldRetry and attempts remain.
 * Attempt 0 is the first call. Total calls <= retries + 1.
 */
export async function withRetry<T>(fn: () => Promise<T>, opts: RetryOptions): Promise<T> {
  const sleep = opts.sleep ?? ((ms) => new Promise((r) => setTimeout(r, ms)))
  const random = opts.random ?? Math.random
  let attempt = 0
  // eslint-disable-next-line no-constant-condition
  while (true) {
    try {
      return await fn()
    } catch (err) {
      // Stop when non-retryable or retry budget exhausted.
      if (attempt >= opts.retries || !opts.shouldRetry(err, attempt)) throw err
      await sleep(backoffMs(attempt, opts.baseMs, random))
      attempt++
    }
  }
}
