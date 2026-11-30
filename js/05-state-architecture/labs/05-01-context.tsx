/**
 * Lab 05-01 — split context to avoid unnecessary re-renders
 */
import {
  createContext,
  useCallback,
  useContext,
  useState,
  type ReactNode
} from 'react'

type Theme = 'light' | 'dark'

const ThemeValueContext = createContext<Theme | null>(null)
const ThemeSetContext = createContext<((t: Theme) => void) | null>(null)

export function ThemeProvider({ children }: { children: ReactNode }) {
  // Split value vs setter so consumers of only the setter skip re-renders on theme change.
  const [theme, setTheme] = useState<Theme>('light')
  // Stable identity — setter context never changes.
  const set = useCallback((t: Theme) => setTheme(t), [])

  return (
    <ThemeSetContext.Provider value={set}>
      <ThemeValueContext.Provider value={theme}>{children}</ThemeValueContext.Provider>
    </ThemeSetContext.Provider>
  )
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
