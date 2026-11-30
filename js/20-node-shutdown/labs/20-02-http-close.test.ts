// @vitest-environment node
import { describe, expect, it, vi } from 'vitest'
import {
  closeServer,
  createInflight,
  gracefulShutdown,
  waitForDrain
} from './20-02-http-close'

describe('20-02 http close', () => {
  it('tracks inflight', () => {
    const f = createInflight()
    f.begin()
    f.begin()
    expect(f.count()).toBe(2)
    f.end()
    expect(f.count()).toBe(1)
    f.end()
    expect(f.count()).toBe(0)
  })

  it('closeServer resolves on close callback', async () => {
    const server = {
      close: (cb?: (err?: Error) => void) => {
        cb?.()
      }
    }
    await expect(closeServer(server)).resolves.toBeUndefined()
  })

  it('waitForDrain waits until zero', async () => {
    const f = createInflight()
    f.begin()
    setTimeout(() => f.end(), 20)
    await waitForDrain(f, undefined, 5)
    expect(f.count()).toBe(0)
  })

  it('gracefulShutdown drains then closes', async () => {
    const f = createInflight()
    f.begin()
    const close = vi.fn((cb?: (err?: Error) => void) => {
      cb?.()
    })
    const server = { close }
    const ac = new AbortController()
    setTimeout(() => f.end(), 15)
    await gracefulShutdown(server, f, ac.signal)
    expect(close).toHaveBeenCalledTimes(1)
    expect(f.count()).toBe(0)
  })

  it('closeServer rejects when already aborted', async () => {
    const ac = new AbortController()
    ac.abort()
    const server = { close: () => {} }
    await expect(closeServer(server, ac.signal)).rejects.toMatchObject({
      name: 'AbortError'
    })
  })
})
