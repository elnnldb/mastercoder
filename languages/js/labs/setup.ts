import '@testing-library/jest-dom/vitest'

/**
 * Node 22+ exposes an experimental `localStorage` global that is undefined
 * unless `--localstorage-file` is set, and it can shadow jsdom's storage.
 * Ensure tests get a working Web Storage implementation.
 */
function ensureLocalStorage(): void {
  try {
    const existing = globalThis.localStorage
    if (existing && typeof existing.getItem === 'function' && typeof existing.clear === 'function') {
      // Probe — jsdom may throw SecurityError on opaque origins.
      existing.getItem('__probe__')
      return
    }
  } catch {
    // fall through to polyfill
  }

  const store = new Map<string, string>()
  const storage: Storage = {
    get length() {
      return store.size
    },
    clear() {
      store.clear()
    },
    getItem(key: string) {
      return store.has(key) ? (store.get(key) as string) : null
    },
    key(index: number) {
      return [...store.keys()][index] ?? null
    },
    removeItem(key: string) {
      store.delete(key)
    },
    setItem(key: string, value: string) {
      store.set(key, String(value))
    }
  }

  Object.defineProperty(globalThis, 'localStorage', {
    value: storage,
    configurable: true,
    writable: true
  })

  if (typeof window !== 'undefined') {
    Object.defineProperty(window, 'localStorage', {
      value: storage,
      configurable: true,
      writable: true
    })
  }
}

ensureLocalStorage()
