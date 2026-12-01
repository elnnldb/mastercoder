import { describe, expect, it } from 'vitest'
import { applyResponse, decideGet, parseMaxAge } from './15-06-http-cache'

describe('15-06 http cache', () => {
  it('parseMaxAge', () => {
    expect(parseMaxAge('public, max-age=60')).toBe(60)
    expect(parseMaxAge(undefined)).toBe(0)
  })

  it('fresh hit / stale revalidate / miss', () => {
    const entry = {
      body: 'x',
      etag: '"a"',
      storedAt: 1000,
      maxAgeSec: 10
    }
    expect(decideGet(entry, 5000)).toEqual({ action: 'hit', body: 'x' })
    expect(decideGet(entry, 20000)).toEqual({
      action: 'revalidate',
      ifNoneMatch: '"a"'
    })
    const { etag: _e, ...noEtag } = entry
    expect(decideGet(noEtag, 20000)).toEqual({ action: 'miss' })
    expect(decideGet(undefined, 1)).toEqual({ action: 'miss' })
  })

  it('applyResponse 200 and 304', () => {
    const e200 = applyResponse(
      undefined,
      200,
      'hello',
      { etag: '"v1"', 'cache-control': 'max-age=30' },
      1000
    )
    expect(e200).toEqual({
      body: 'hello',
      etag: '"v1"',
      storedAt: 1000,
      maxAgeSec: 30
    })
    const e304 = applyResponse(e200, 304, '', {}, 5000)
    expect(e304).toEqual({ ...e200!, storedAt: 5000 })
  })
})
