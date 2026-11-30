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
  // TODO: value state + register tab values for keyboard order
  return <div>{children}</div>
}

export function TabList({ children }: { children: ReactNode }) {
  return <div role="tablist">{children}</div>
}

export function Tab({
  value,
  ...rest
}: { value: string } & ButtonHTMLAttributes<HTMLButtonElement>) {
  // TODO: role=tab, aria-selected, onClick, onKeyDown ArrowLeft/Right
  void useTabsCtx
  void value
  return (
    <button type="button" {...rest}>
      {rest.children}
    </button>
  )
}

export function TabPanel({ value, children }: { value: string; children: ReactNode }) {
  // TODO: render only when selected; role=tabpanel
  void value
  return <div>{children}</div>
}

Tabs.List = TabList
Tabs.Tab = Tab
Tabs.Panel = TabPanel

// types used by learner
export type { KeyboardEvent }
