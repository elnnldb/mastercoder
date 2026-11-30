import { describe, expect, it, vi } from 'vitest'
import { createStore, readWithSubscription } from './05-03-external-store'

describe('05-03 external store', () => {
  it('setState notifies subscribers', () => {
    const store = createStore(0)
    const spy = vi.fn()
    const unsub = store.subscribe(spy)
    store.setState(1)
    expect(store.getState()).toBe(1)
    expect(spy).toHaveBeenCalledTimes(1)
    store.setState((n) => n + 1)
    expect(store.getState()).toBe(2)
    unsub()
    store.setState(3)
    expect(spy).toHaveBeenCalledTimes(2)
  })

  it('readWithSubscription', () => {
    const store = createStore('a')
    const onChange = vi.fn()
    const { getSnapshot, unsubscribe } = readWithSubscription(store, onChange)
    expect(getSnapshot()).toBe('a')
    store.setState('b')
    expect(onChange).toHaveBeenCalled()
    expect(getSnapshot()).toBe('b')
    unsubscribe()
    store.setState('c')
    expect(onChange).toHaveBeenCalledTimes(1)
  })
})
