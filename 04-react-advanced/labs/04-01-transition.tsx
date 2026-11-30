/**
 * Lab 04-01 — useTransition for expensive filter
 */
import { useState, useTransition } from 'react'

export function SearchBigList({ items }: { items: string[] }) {
  const [query, setQuery] = useState('')
  const [deferredQuery, setDeferredQuery] = useState('')
  const [isPending, startTransition] = useTransition()

  // TODO: update query urgently; update deferredQuery inside startTransition
  // Filter items by deferredQuery (case-insensitive includes)

  const visible = items.filter(() => false)

  return (
    <div>
      <input
        aria-label="search"
        value={query}
        onChange={(e) => {
          /* TODO */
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
