import { describe, expect, it } from 'vitest'
import {
  getCorrelationId,
  newCorrelationId,
  withCorrelation,
  withCorrelationAsync
} from './21-01-correlation'

describe('21-01 correlation', () => {
  it('binds and restores', () => {
    expect(getCorrelationId()).toBeUndefined()
    const v = withCorrelation('req-1', () => getCorrelationId())
    expect(v).toBe('req-1')
    expect(getCorrelationId()).toBeUndefined()
  })

  it('nests', () => {
    withCorrelation('outer', () => {
      expect(getCorrelationId()).toBe('outer')
      withCorrelation('inner', () => {
        expect(getCorrelationId()).toBe('inner')
      })
      expect(getCorrelationId()).toBe('outer')
    })
  })

  it('async bind', async () => {
    const id = await withCorrelationAsync('async-1', async () => {
      await Promise.resolve()
      return getCorrelationId()
    })
    expect(id).toBe('async-1')
    expect(getCorrelationId()).toBeUndefined()
  })

  it('newCorrelationId uses rng', () => {
    expect(newCorrelationId(() => 0.5)).toMatch(/-/)
  })
})
