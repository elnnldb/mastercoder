/**
 * Lab 03-02 — effects done right
 *
 * Abort in-flight work on dependency change / unmount. External stores need
 * an unsubscribe returned from the effect cleanup.
 */
import { useEffect, useState } from 'react'

export type User = { id: string; name: string }

type Status = { kind: 'loading' } | { kind: 'error' } | { kind: 'data'; user: User }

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
  const [status, setStatus] = useState<Status>({ kind: 'loading' })

  useEffect(() => {
    const ac = new AbortController()
    setStatus({ kind: 'loading' })

    fetchUser(userId, ac.signal)
      .then((user) => {
        if (ac.signal.aborted) return
        setStatus({ kind: 'data', user })
      })
      .catch((err: unknown) => {
        // Ignore aborts from cleanup / id change — only surface real failures.
        if (ac.signal.aborted) return
        const name = err && typeof err === 'object' && 'name' in err ? String((err as { name: unknown }).name) : ''
        if (name === 'AbortError') return
        setStatus({ kind: 'error' })
      })

    return () => ac.abort()
  }, [userId, fetchUser])

  if (status.kind === 'loading') return <div data-testid="status">loading</div>
  if (status.kind === 'error') return <div data-testid="status">error</div>
  return <div data-testid="status">{status.user.name}</div>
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
  useEffect(() => {
    // Cleanup MUST call the unsubscribe the store returned.
    return subscribe(setNow)
  }, [subscribe])
  return <div data-testid="now">{now}</div>
}
