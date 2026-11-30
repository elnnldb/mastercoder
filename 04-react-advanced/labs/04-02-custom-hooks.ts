/**
 * Lab 04-02 — custom hooks
 *
 * Extract reusable stateful logic; keep side effects in effects/setters,
 * not during render.
 */
import { useEffect, useRef, useState } from 'react'

/** Previous render's value (undefined on first render). */
export function usePrevious<T>(value: T): T | undefined {
  const ref = useRef<T | undefined>(undefined)
  // Return first, then update — so callers see the prior render's value.
  useEffect(() => {
    ref.current = value
  })
  return ref.current
}

/** LocalStorage-backed state. Sync write on change. */
export function useLocalStorage<T>(key: string, initial: T): [T, (v: T) => void] {
  const [value, setValue] = useState<T>(() => {
    try {
      const raw = localStorage.getItem(key)
      if (raw == null) return initial
      return JSON.parse(raw) as T
    } catch {
      return initial
    }
  })

  const set = (next: T) => {
    setValue(next)
    // Write immediately so a remount in the same session sees the update.
    localStorage.setItem(key, JSON.stringify(next))
  }

  return [value, set]
}

/**
 * useOnline: tracks navigator.onLine with window online/offline events.
 */
export function useOnline(): boolean {
  const [online, setOnline] = useState(() =>
    typeof navigator !== 'undefined' ? navigator.onLine : true
  )

  useEffect(() => {
    const sync = () => setOnline(navigator.onLine)
    window.addEventListener('online', sync)
    window.addEventListener('offline', sync)
    return () => {
      window.removeEventListener('online', sync)
      window.removeEventListener('offline', sync)
    }
  }, [])

  return online
}
