/**
 * Lab 03-01 — understand render batching & derived state
 *
 * Prefer functional setState when next value depends on previous.
 * Derive filtered lists during render — do not mirror props into effect state.
 */
import { useState } from 'react'

/**
 * Clicking "bump" must increment by 3 in ONE render cycle using functional updates.
 * (Three separate setCount(count + 1) would be wrong / only +1 with stale state.)
 */
export function TripleBump() {
  const [count, setCount] = useState(0)
  return (
    <div>
      <span data-testid="count">{count}</span>
      <button
        type="button"
        onClick={() => {
          // Each updater sees the previous queued value — net +3 in one batch.
          setCount((c) => c + 1)
          setCount((c) => c + 1)
          setCount((c) => c + 1)
        }}
      >
        bump
      </button>
    </div>
  )
}

/**
 * Show filtered todos. Do NOT keep a separate `filtered` state updated in useEffect.
 */
export type Todo = { id: string; text: string; done: boolean }

export function TodoFilter({ todos }: { todos: Todo[] }) {
  const [query, setQuery] = useState('')
  const [onlyOpen, setOnlyOpen] = useState(false)
  // Derived every render from props + local filters — single source of truth.
  const q = query.toLowerCase()
  const visible = todos.filter((t) => {
    if (onlyOpen && t.done) return false
    if (q && !t.text.toLowerCase().includes(q)) return false
    return true
  })
  return (
    <div>
      <input
        aria-label="query"
        value={query}
        onChange={(e) => setQuery(e.target.value)}
      />
      <label>
        <input
          type="checkbox"
          checked={onlyOpen}
          onChange={(e) => setOnlyOpen(e.target.checked)}
        />
        open only
      </label>
      <ul>
        {visible.map((t) => (
          <li key={t.id}>{t.text}</li>
        ))}
      </ul>
    </div>
  )
}
