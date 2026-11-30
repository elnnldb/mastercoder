/**
 * Lab 07-01 — interactive counter (RTL practice)
 *
 * - Show count in <output role="status" aria-live="polite">
 * - Buttons: +, -, reset (accessible names)
 * - Decrement disabled at 0; never go below 0
 * - Reset restores `initial`
 */
import { useState } from 'react'

export function Counter({ initial = 0 }: { initial?: number }) {
  const [count, setCount] = useState(initial)

  return (
    <div>
      {/* role=status is implicit on <output>; aria-live for screen readers */}
      <output aria-live="polite">{count}</output>
      <button type="button" onClick={() => setCount((c) => c + 1)}>
        +
      </button>
      <button
        type="button"
        disabled={count === 0}
        onClick={() => setCount((c) => Math.max(0, c - 1))}
      >
        -
      </button>
      <button type="button" onClick={() => setCount(initial)}>
        reset
      </button>
    </div>
  )
}
