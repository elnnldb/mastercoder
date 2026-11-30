import { describe, expect, it, vi } from 'vitest'
import { abortableDelay, withTimeout } from './01-03-abort'

describe('01-03 abort', () => {
  it('abortableDelay resolves when not aborted', async () => {
    vi.useFakeTimers()
    const p = abortableDelay(100)
    await vi.advanceTimersByTimeAsync(100)
    await expect(p).resolves.toBeUndefined()
    vi.useRealTimers()
  })

  it('abortableDelay rejects on abort', async () => {
    vi.useFakeTimers()
    const c = new AbortController()
    const p = abortableDelay(1000, c.signal)
    c.abort()
    await expect(p).rejects.toMatchObject({ name: 'AbortError' })
    vi.useRealTimers()
  })

  it('withTimeout aborts slow work', async () => {
    vi.useFakeTimers()
    const p = withTimeout((signal) => abortableDelay(5000, signal), 50)
    const assertion = expect(p).rejects.toMatchObject({ name: 'AbortError' })
    await vi.advanceTimersByTimeAsync(50)
    await assertion
    vi.useRealTimers()
  })
})
