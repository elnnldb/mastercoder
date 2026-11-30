import { describe, expect, it } from 'vitest'
import {
  AppError,
  NotFoundError,
  ValidationError,
  errorChainCodes,
  isAppError
} from './13-01-app-error'

describe('13-01 AppError', () => {
  it('NotFoundError shape', () => {
    const e = new NotFoundError('Scan', '2690')
    expect(e).toBeInstanceOf(AppError)
    expect(e.code).toBe('NOT_FOUND')
    expect(e.message).toMatch(/Scan.*2690/i)
    expect(isAppError(e)).toBe(true)
    expect(isAppError(new Error('x'))).toBe(false)
  })

  it('cause chain codes', () => {
    const inner = new ValidationError('bad id')
    const outer = new NotFoundError('Scan', 'x', inner)
    expect(errorChainCodes(outer)).toEqual(['NOT_FOUND', 'VALIDATION'])
  })
})
