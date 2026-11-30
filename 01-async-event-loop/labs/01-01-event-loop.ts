/**
 * Lab 01-01 — predict & produce event-loop order
 *
 * Return the array of labels in the order they log for the classic pattern:
 * sync, promise, timeout, nested promise inside timeout, etc.
 *
 * Implement `runSchedule` so tests see the real order; implement `predictOrder`
 * as your mental model (must match).
 */

export function predictOrder(): string[] {
  // TODO: return expected order of labels from runSchedule without relying on runSchedule
  throw new Error('TODO: predictOrder')
}

export async function runSchedule(log: (label: string) => void): Promise<void> {
  log('sync-1')
  setTimeout(() => {
    log('timeout-1')
    Promise.resolve().then(() => log('micro-in-timeout'))
  }, 0)
  Promise.resolve().then(() => {
    log('micro-1')
    Promise.resolve().then(() => log('micro-2'))
  })
  log('sync-2')
  // Wait long enough for macrotask
  await new Promise<void>((r) => setTimeout(r, 10))
}
