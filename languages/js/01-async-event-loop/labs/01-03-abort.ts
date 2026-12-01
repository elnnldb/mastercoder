/**
 * Lab 01-03 — AbortController
 *
 * Always wire AbortSignal into async work so timeouts/unmounts can cancel
 * timers and ignore late results.
 */

function abortError(): Error {
  if (typeof DOMException !== 'undefined') {
    return new DOMException('Aborted', 'AbortError')
  }
  return Object.assign(new Error('Aborted'), { name: 'AbortError' })
}

/** Delay that rejects with DOMException/Error name 'AbortError' if aborted. */
export function abortableDelay(ms: number, signal?: AbortSignal): Promise<void> {
  return new Promise((resolve, reject) => {
    if (signal?.aborted) {
      reject(abortError())
      return
    }

    const onAbort = () => {
      clearTimeout(timer)
      reject(abortError())
    }

    const timer = setTimeout(() => {
      signal?.removeEventListener('abort', onAbort)
      resolve()
    }, ms)

    signal?.addEventListener('abort', onAbort, { once: true })
  })
}

/**
 * Run work(signal). If aborted before completion, reject with AbortError
 * and do not leave dangling timers (clear them).
 */
export async function withTimeout<T>(
  work: (signal: AbortSignal) => Promise<T>,
  ms: number
): Promise<T> {
  const ac = new AbortController()
  // Abort the shared signal when the wall-clock budget expires.
  const timer = setTimeout(() => ac.abort(), ms)
  try {
    return await work(ac.signal)
  } finally {
    // Prevent the timeout from firing after work already settled.
    clearTimeout(timer)
  }
}
