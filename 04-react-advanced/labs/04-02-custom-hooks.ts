/**
 * Lab 04-02 — custom hooks
 */
import { useEffect, useRef, useState } from 'react'

/** Previous render's value (undefined on first render). */
export function usePrevious<T>(value: T): T | undefined {
  // TODO
  throw new Error('TODO: usePrevious')
}

/** LocalStorage-backed state. Sync write on change. */
export function useLocalStorage<T>(key: string, initial: T): [T, (v: T) => void] {
  // TODO
  throw new Error('TODO: useLocalStorage')
}

/**
 * useOnline: tracks navigator.onLine with window online/offline events.
 */
export function useOnline(): boolean {
  // TODO
  throw new Error('TODO: useOnline')
}
