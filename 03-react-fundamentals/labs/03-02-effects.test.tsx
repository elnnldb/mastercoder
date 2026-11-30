import { describe, expect, it, vi } from 'vitest'
import { render, screen, waitFor } from '@testing-library/react'
import { Clock, UserCard } from './03-02-effects'

describe('03-02 effects', () => {
  it('UserCard loads and ignores stale', async () => {
    let resolveA!: (u: { id: string; name: string }) => void
    let resolveB!: (u: { id: string; name: string }) => void
    const fetchUser = vi.fn((id: string, _signal: AbortSignal) => {
      return new Promise<{ id: string; name: string }>((resolve, reject) => {
        _signal.addEventListener('abort', () =>
          reject(Object.assign(new Error('aborted'), { name: 'AbortError' }))
        )
        if (id === 'a') resolveA = resolve
        else resolveB = resolve
      })
    })

    const { rerender } = render(<UserCard userId="a" fetchUser={fetchUser} />)
    expect(screen.getByTestId('status')).toHaveTextContent(/load/i)
    rerender(<UserCard userId="b" fetchUser={fetchUser} />)
    resolveA({ id: 'a', name: 'Stale' })
    resolveB({ id: 'b', name: 'Fresh' })
    await waitFor(() => expect(screen.getByTestId('status')).toHaveTextContent('Fresh'))
    expect(screen.queryByText('Stale')).toBeNull()
  })

  it('Clock unsubscribes', () => {
    const unsub = vi.fn()
    const subscribe = vi.fn((cb: (n: number) => void) => {
      cb(123)
      return unsub
    })
    const { unmount } = render(<Clock subscribe={subscribe} />)
    expect(screen.getByTestId('now')).toHaveTextContent('123')
    unmount()
    expect(unsub).toHaveBeenCalledTimes(1)
  })
})
