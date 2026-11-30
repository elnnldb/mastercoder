/**
 * Lab 05-01 — split context to avoid unnecessary re-renders
 */
import {
  createContext,
  useCallback,
  useContext,
  useMemo,
  useState,
  type ReactNode
} from 'react'

type Theme = 'light' | 'dark'

const ThemeValueContext = createContext<Theme | null>(null)
const ThemeSetContext = createContext<((t: Theme) => void) | null>(null)

export function ThemeProvider({ children }: { children: ReactNode }) {
  // TODO: provide value + setter in separate contexts; memoize setter
  return <>{children}</>
}

export function useTheme() {
  const v = useContext(ThemeValueContext)
  if (v == null) throw new Error('useTheme outside provider')
  return v
}

export function useSetTheme() {
  const s = useContext(ThemeSetContext)
  if (s == null) throw new Error('useSetTheme outside provider')
  return s
}

export function ThemeToggle() {
  const set = useSetTheme()
  const theme = useTheme()
  return (
    <button type="button" onClick={() => set(theme === 'light' ? 'dark' : 'light')}>
      {theme}
    </button>
  )
}
