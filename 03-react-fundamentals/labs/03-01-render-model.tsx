/**
 * Lab 03-01 — understand render batching & derived state
 */
import { useState } from 'react'

/**
 * Clicking "bump" must increment by 3 in ONE render cycle using functional updates.
 * (Three separate setCount(count + 1) would be wrong / only +1 with stale state.)
 */
export function TripleBump() {
  const [count, setCount] = useState(0)
  // TODO
  return (
    <div>
      <span data-testid="count">{count}</span>
      <button type="button" onClick={() => {}}>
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
  // TODO: derive visible list during render
  const visible: Todo[] = []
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
