import { describe, expect, it } from 'vitest'
import { renderHook, act } from '@testing-library/react'
import { useLocalStorage, useOnline, usePrevious } from './04-02-custom-hooks'

describe('04-02 custom hooks', () => {
  it('usePrevious', () => {
    const { result, rerender } = renderHook(({ v }) => usePrevious(v), {
      initialProps: { v: 1 }
    })
    expect(result.current).toBeUndefined()
    rerender({ v: 2 })
    expect(result.current).toBe(1)
    rerender({ v: 3 })
    expect(result.current).toBe(2)
  })

  it('useLocalStorage', () => {
    localStorage.clear()
    const { result } = renderHook(() => useLocalStorage('k', { n: 1 }))
    expect(result.current[0]).toEqual({ n: 1 })
    act(() => result.current[1]({ n: 2 }))
    expect(result.current[0]).toEqual({ n: 2 })
    expect(JSON.parse(localStorage.getItem('k')!)).toEqual({ n: 2 })
  })

  it('useOnline tracks online/offline events', () => {
    Object.defineProperty(window.navigator, 'onLine', {
      configurable: true,
      get: () => true
    })
    const { result } = renderHook(() => useOnline())
    expect(result.current).toBe(true)
    act(() => {
      Object.defineProperty(window.navigator, 'onLine', {
        configurable: true,
        get: () => false
      })
      window.dispatchEvent(new Event('offline'))
    })
    expect(result.current).toBe(false)
    act(() => {
      Object.defineProperty(window.navigator, 'onLine', {
        configurable: true,
        get: () => true
      })
      window.dispatchEvent(new Event('online'))
    })
    expect(result.current).toBe(true)
  })
})
