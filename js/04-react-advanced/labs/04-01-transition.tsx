/**
 * Lab 04-01 — useTransition for expensive filter
 *
 * Keep the input urgent (responsive typing); defer the heavy list update
 * so React can keep the UI snappy under load.
 */
import { useState, useTransition } from 'react'

export function SearchBigList({ items }: { items: string[] }) {
  const [query, setQuery] = useState('')
  const [deferredQuery, setDeferredQuery] = useState('')
  const [isPending, startTransition] = useTransition()

  const q = deferredQuery.toLowerCase()
  const visible = items.filter((item) => item.toLowerCase().includes(q))

  return (
    <div>
      <input
        aria-label="search"
        value={query}
        onChange={(e) => {
          const next = e.target.value
          // Urgent: mirror keystrokes into the controlled input immediately.
          setQuery(next)
          // Deferred: filter work can wait a frame under concurrent rendering.
          startTransition(() => setDeferredQuery(next))
        }}
      />
      {isPending ? <span data-testid="pending">pending</span> : null}
      <ul>
        {visible.map((item) => (
          <li key={item}>{item}</li>
        ))}
      </ul>
    </div>
  )
}
