/**
 * Lab 08-01 — compound Tabs
 */
import {
  createContext,
  useContext,
  useState,
  type ReactNode,
  type ButtonHTMLAttributes
} from 'react'

type TabsCtx = {
  value: string
  setValue: (v: string) => void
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
  // TODO
  return <div>{children}</div>
}

export function TabList({ children }: { children: ReactNode }) {
  return <div role="tablist">{children}</div>
}

export function Tab({
  value,
  ...rest
}: { value: string } & ButtonHTMLAttributes<HTMLButtonElement>) {
  // TODO: role=tab, aria-selected, onClick sets value
  return (
    <button type="button" {...rest}>
      {rest.children}
    </button>
  )
}

export function TabPanel({ value, children }: { value: string; children: ReactNode }) {
  // TODO: render only when selected; role=tabpanel
  return <div>{children}</div>
}

Tabs.List = TabList
Tabs.Tab = Tab
Tabs.Panel = TabPanel
