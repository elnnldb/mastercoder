/**
 * Lab 03-02 — effects done right
 */
import { useEffect, useState } from 'react'

export type User = { id: string; name: string }

/**
 * Fetch user by id. Must:
 * - abort/ignore stale responses when id changes quickly
 * - show loading / error / data
 * - not set state after unmount (abort handles this)
 */
export function UserCard({
  userId,
  fetchUser
}: {
  userId: string
  fetchUser: (id: string, signal: AbortSignal) => Promise<User>
}) {
  // TODO
  return <div data-testid="status">todo</div>
}

/**
 * Subscribe to an external store. Must unsubscribe on cleanup.
 */
export function Clock({
  subscribe
}: {
  subscribe: (cb: (now: number) => void) => () => void
}) {
  const [now, setNow] = useState(() => Date.now())
  // TODO
  return <div data-testid="now">{now}</div>
}
