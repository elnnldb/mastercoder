/**
 * Lab 06-01 — memo only when props are stable
 */
import { memo, useCallback, useState, type ReactNode } from 'react'

export let expensiveRenderCount = 0
export function resetExpensiveRenderCount() {
  expensiveRenderCount = 0
}

export const ExpensiveChild = memo(function ExpensiveChild({
  label,
  onPing
}: {
  label: string
  onPing: () => void
}) {
  expensiveRenderCount++
  return (
    <button type="button" onClick={onPing}>
      {label}
    </button>
  )
})

/**
 * Parent has unrelated state `n`. Toggling n must NOT re-render ExpensiveChild.
 * Hint: stabilize onPing with useCallback OR avoid inline unstable identity.
 */
export function Parent() {
  const [n, setN] = useState(0)
  const [label] = useState('child')
  // Stable callback so memo'd child skips re-render when only `n` ticks.
  const onPing = useCallback(() => {}, [])

  return (
    <div>
      <button type="button" onClick={() => setN((x) => x + 1)}>
        tick {n}
      </button>
      <ExpensiveChild label={label} onPing={onPing} />
    </div>
  )
}

export function Wrapper({ children }: { children: ReactNode }) {
  return <div>{children}</div>
}
