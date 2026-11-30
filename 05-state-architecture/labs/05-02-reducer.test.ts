import { describe, expect, it } from 'vitest'
import { fetchReducer, type FetchState } from './05-02-reducer'

describe('05-02 reducer', () => {
  it('happy path', () => {
    let s: FetchState<number> = { status: 'idle' }
    s = fetchReducer(s, { type: 'start' })
    expect(s).toEqual({ status: 'loading' })
    s = fetchReducer(s, { type: 'success', data: 42 })
    expect(s).toEqual({ status: 'success', data: 42 })
    s = fetchReducer(s, { type: 'reset' })
    expect(s).toEqual({ status: 'idle' })
  })

  it('ignores illegal success from idle', () => {
    const s: FetchState<number> = { status: 'idle' }
    expect(fetchReducer(s, { type: 'success', data: 1 })).toEqual(s)
  })

  it('error from loading', () => {
    const s = fetchReducer<number>({ status: 'loading' }, { type: 'error', error: 'nope' })
    expect(s).toEqual({ status: 'error', error: 'nope' })
  })
})
