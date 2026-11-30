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
  // TODO
  throw new Error('TODO: createMemoryKv')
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
  // TODO
  throw new Error('TODO: getOrSet')
}
