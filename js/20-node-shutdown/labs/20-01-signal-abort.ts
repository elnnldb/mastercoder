/**
 * Lab 20-01 — Process signals → AbortSignal
 *
 * Production: K8s/Docker send SIGTERM. Map signals to one AbortSignal so
 * every subsystem shares the same cancel tree.
 */

export type SignalEmitter = {
  on(event: string, listener: (...args: unknown[]) => void): void
  off(event: string, listener: (...args: unknown[]) => void): void
}

/**
 * Abort when any of `signals` fires on `emitter` (injectable process).
 * Already-aborted if `parent` is aborted. Cleans up listeners after abort.
 */
export function abortOnSignals(
  signals: string[],
  emitter: SignalEmitter,
  parent?: AbortSignal
): AbortSignal {
  const ac = new AbortController()

  if (parent?.aborted) {
    ac.abort(parent.reason)
    return ac.signal
  }

  const onAbort = () => {
    cleanup()
    if (!ac.signal.aborted) ac.abort(parent?.reason)
  }

  const onSignal = () => {
    cleanup()
    if (!ac.signal.aborted) ac.abort()
  }

  const cleanup = () => {
    parent?.removeEventListener('abort', onAbort)
    for (const s of signals) emitter.off(s, onSignal)
  }

  parent?.addEventListener('abort', onAbort, { once: true })
  for (const s of signals) emitter.on(s, onSignal)

  return ac.signal
}

/** True when signal is aborted (helper for call sites). */
export function isShuttingDown(signal: AbortSignal): boolean {
  return signal.aborted
}
