import { describe, expect, it, vi } from 'vitest'
import { backoffMs, withRetry } from './15-03-retry-backoff'

describe('15-03 retry backoff', () => {
  it('backoffMs full jitter bounds', () => {
    expect(backoffMs(0, 100, () => 0)).toBe(50)
    expect(backoffMs(0, 100, () => 1)).toBe(100)
    expect(backoffMs(2, 100, () => 1)).toBe(400)
  })

  it('retries then succeeds', async () => {
    const sleep = vi.fn(async () => {})
    let n = 0
    const fn = vi.fn(async () => {
      n++
      if (n < 3) throw new Error('tmp')
      return 'ok'
    })
    await expect(
      withRetry(fn, {
        retries: 5,
        baseMs: 10,
        shouldRetry: () => true,
        sleep,
        random: () => 1
      })
    ).resolves.toBe('ok')
    expect(fn).toHaveBeenCalledTimes(3)
    expect(sleep).toHaveBeenCalled()
  })

  it('does not retry non-retryable', async () => {
    const fn = vi.fn(async () => {
      throw new Error('nope')
    })
    await expect(
      withRetry(fn, {
        retries: 5,
        baseMs: 10,
        shouldRetry: () => false,
        sleep: async () => {},
        random: () => 1
      })
    ).rejects.toThrow('nope')
    expect(fn).toHaveBeenCalledTimes(1)
  })
})
