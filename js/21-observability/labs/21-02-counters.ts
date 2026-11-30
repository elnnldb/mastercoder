/**
 * Lab 21-02 — Counter façade
 *
 * In-process counters with sorted label keys so series identity is stable.
 */

export type Labels = Record<string, string>

function seriesKey(name: string, labels: Labels = {}): string {
  const parts = Object.keys(labels)
    .sort()
    .map((k) => `${k}=${labels[k]}`)
  return `${name}|${parts.join(',')}`
}

export function createCounters() {
  const store = new Map<string, number>()

  return {
    inc(name: string, labels: Labels = {}, delta = 1) {
      const key = seriesKey(name, labels)
      store.set(key, (store.get(key) ?? 0) + delta)
    },
    get(name: string, labels: Labels = {}): number {
      return store.get(seriesKey(name, labels)) ?? 0
    },
    snapshot(): Record<string, number> {
      return Object.fromEntries(store.entries())
    }
  }
}

export type Counters = ReturnType<typeof createCounters>
