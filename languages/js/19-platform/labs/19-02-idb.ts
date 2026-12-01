/**
 * Lab 19-02 — tiny IndexedDB-like kv store (in-memory fake for tests)
 *
 * Real IDB is async + transactional. Implement the same async surface
 * over a Map so the API design is practiced without jsdom IDB flakiness.
 */

export type KvStore = {
  get<T>(key: string): Promise<T | undefined>
  set<T>(key: string, value: T): Promise<void>
  delete(key: string): Promise<void>
  keys(): Promise<string[]>
  clear(): Promise<void>
}

export function createMemoryKv(): KvStore {
  const map = new Map<string, unknown>()
  return {
    async get<T>(key: string): Promise<T | undefined> {
      return map.get(key) as T | undefined
    },
    async set<T>(key: string, value: T): Promise<void> {
      map.set(key, value)
    },
    async delete(key: string): Promise<void> {
      map.delete(key)
    },
    async keys(): Promise<string[]> {
      return [...map.keys()]
    },
    async clear(): Promise<void> {
      map.clear()
    }
  }
}

/**
 * Cache-aside helper: return cached value or compute, store, return.
 * If compute throws, do not write cache.
 */
export async function getOrSet<T>(
  store: KvStore,
  key: string,
  compute: () => Promise<T>
): Promise<T> {
  const cached = await store.get<T>(key)
  if (cached !== undefined) return cached
  // Only write on success — failed computes stay uncached for retry.
  const value = await compute()
  await store.set(key, value)
  return value
}
