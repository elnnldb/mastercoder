/**
 * Lab 08-01 — compound Tabs
 *
 * Requirements:
 * - Context shares selected value
 * - Tab: role=tab, aria-selected, click selects
 * - TabPanel: role=tabpanel, only selected renders
 * - ArrowRight / ArrowLeft on focused tab moves selection
 */
import {
  createContext,
  useContext,
  useEffect,
  useState,
  type ReactNode,
  type ButtonHTMLAttributes,
  type KeyboardEvent
} from 'react'

type TabsCtx = {
  value: string
  setValue: (v: string) => void
  values: string[]
  register: (v: string) => void
}

const Ctx = createContext<TabsCtx | null>(null)

function useTabsCtx() {
  const c = useContext(Ctx)
  if (!c) throw new Error('Tabs compound outside provider')
  return c
}

export function Tabs({
  defaultValue,
  children
}: {
  defaultValue: string
  children: ReactNode
}) {
  const [value, setValue] = useState(defaultValue)
  const [values, setValues] = useState<string[]>([])

  // Collect tab ids in render order so ArrowLeft/Right can walk them.
  const register = (v: string) => {
    setValues((prev) => (prev.includes(v) ? prev : [...prev, v]))
  }

  return (
    <Ctx.Provider value={{ value, setValue, values, register }}>
      <div>{children}</div>
    </Ctx.Provider>
  )
}

export function TabList({ children }: { children: ReactNode }) {
  return <div role="tablist">{children}</div>
}

export function Tab({
  value,
  ...rest
}: { value: string } & ButtonHTMLAttributes<HTMLButtonElement>) {
  const { value: selected, setValue, values, register } = useTabsCtx()
  const selectedHere = selected === value

  useEffect(() => {
    register(value)
    // eslint-disable-next-line react-hooks/exhaustive-deps -- register once per tab value
  }, [value])

  function onKeyDown(e: KeyboardEvent<HTMLButtonElement>) {
    if (e.key !== 'ArrowRight' && e.key !== 'ArrowLeft') return
    e.preventDefault()
    const i = values.indexOf(value)
    if (i < 0) return
    const next =
      e.key === 'ArrowRight'
        ? values[(i + 1) % values.length]
        : values[(i - 1 + values.length) % values.length]
    if (next != null) setValue(next)
  }

  return (
    <button
      type="button"
      role="tab"
      aria-selected={selectedHere}
      onClick={() => setValue(value)}
      onKeyDown={onKeyDown}
      {...rest}
    >
      {rest.children}
    </button>
  )
}

export function TabPanel({ value, children }: { value: string; children: ReactNode }) {
  const { value: selected } = useTabsCtx()
  // Unmount inactive panels — keeps DOM lean and matches a11y expectations.
  if (selected !== value) return null
  return <div role="tabpanel">{children}</div>
}

Tabs.List = TabList
Tabs.Tab = Tab
Tabs.Panel = TabPanel

// types used by learner
export type { KeyboardEvent }
