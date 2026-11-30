/**
 * Lab 20-02 — HTTP server close / drain pattern
 *
 * `close()` stops accepting; wait for the callback (or promise) before exit.
 * Track in-flight requests so drain can wait without leaking sockets.
 */

export type CloseableServer = {
  close(cb?: (err?: Error) => void): void
}

export type DrainHooks = {
  /** Called when a request starts */
  onStart?: () => void
  /** Called when a request ends */
  onEnd?: () => void
}

/**
 * Track in-flight request count. `begin`/`end` pair around each handler.
 */
export function createInflight() {
  let n = 0
  return {
    begin() {
      n += 1
    },
    end() {
      n = Math.max(0, n - 1)
    },
    count() {
      return n
    }
  }
}

/**
 * Close server and resolve when Node reports closed.
 * Rejects if `signal` aborts first (deadline / second signal).
 */
export function closeServer(
  server: CloseableServer,
  signal?: AbortSignal
): Promise<void> {
  return new Promise((resolve, reject) => {
    if (signal?.aborted) {
      reject(Object.assign(new Error('Aborted'), { name: 'AbortError' }))
      return
    }

    const onAbort = () => {
      reject(Object.assign(new Error('Aborted'), { name: 'AbortError' }))
    }
    signal?.addEventListener('abort', onAbort, { once: true })

    server.close((err) => {
      signal?.removeEventListener('abort', onAbort)
      if (err) reject(err)
      else resolve()
    })
  })
}

/**
 * Wait until inflight count is 0 or signal aborts.
 * `pollMs` injectable for tests.
 */
export async function waitForDrain(
  inflight: { count: () => number },
  signal?: AbortSignal,
  pollMs = 5
): Promise<void> {
  while (inflight.count() > 0) {
    if (signal?.aborted) {
      throw Object.assign(new Error('Aborted'), { name: 'AbortError' })
    }
    await new Promise((r) => setTimeout(r, pollMs))
  }
}

/**
 * Full shutdown: mark abort, wait for in-flight, then close listening server.
 */
export async function gracefulShutdown(
  server: CloseableServer,
  inflight: { count: () => number },
  signal: AbortSignal
): Promise<void> {
  // Caller aborts signal first (or we no-op if already aborted).
  await waitForDrain(inflight, signal)
  await closeServer(server, signal)
}
