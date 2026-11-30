import { describe, expect, it } from 'vitest'
import { NotFoundError, toApiResult, toApiResultAsync } from './13-03-boundary'

describe('13-03 boundary', () => {
  it('maps success and AppError', () => {
    expect(toApiResult(() => 42)).toEqual({ ok: true, data: 42 })
    expect(
      toApiResult(() => {
        throw new NotFoundError('Scan', '1')
      })
    ).toMatchObject({ ok: false, code: 'NOT_FOUND' })
  })

  it('hides internal messages', () => {
    const r = toApiResult(() => {
      throw new Error('ENOENT /secret/path')
    })
    expect(r).toEqual({ ok: false, code: 'INTERNAL', message: 'Internal error' })
  })

  it('async', async () => {
    await expect(toApiResultAsync(async () => 'x')).resolves.toEqual({ ok: true, data: 'x' })
  })
})
