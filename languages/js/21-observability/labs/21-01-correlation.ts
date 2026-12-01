/**
 * Lab 21-01 — Correlation id
 *
 * Bind a request/trace id for the duration of async work without passing it
 * through every function. Sync stack + thenables share the same store.
 */

type Store = { correlationId: string }

const stack: Store[] = []

/** Run `fn` with `correlationId` bound; restores previous context after. */
export function withCorrelation<T>(correlationId: string, fn: () => T): T {
  stack.push({ correlationId })
  try {
    return fn()
  } finally {
    stack.pop()
  }
}

/** Current correlation id, or undefined outside a binding. */
export function getCorrelationId(): string | undefined {
  return stack[stack.length - 1]?.correlationId
}

/** Create a simple unique id (injectable random for tests). */
export function newCorrelationId(random = Math.random): string {
  const t = Date.now().toString(36)
  const r = Math.floor(random() * 1e9).toString(36)
  return `${t}-${r}`
}

/**
 * Async variant: keeps id bound across the awaited promise settlement.
 */
export async function withCorrelationAsync<T>(
  correlationId: string,
  fn: () => Promise<T>
): Promise<T> {
  stack.push({ correlationId })
  try {
    return await fn()
  } finally {
    stack.pop()
  }
}
