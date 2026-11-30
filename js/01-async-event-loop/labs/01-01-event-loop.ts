/**
 * Lab 01-01 — predict & produce event-loop order
 *
 * Sync code runs first. Microtasks (promise then) drain before the next
 * macrotask (setTimeout). Nested micros scheduled during a micro still run
 * before the next macrotask.
 */

export function predictOrder(): string[] {
  // Mentally simulate runSchedule — do not call it.
  return ['sync-1', 'sync-2', 'micro-1', 'micro-2', 'timeout-1', 'micro-in-timeout']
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
