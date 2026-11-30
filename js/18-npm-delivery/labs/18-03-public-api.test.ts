import { describe, expect, it } from 'vitest'
import { isAllowedSubpath, lockExports, publicNames } from './18-03-public-api'

describe('18-03 public api', () => {
  it('publicNames drops underscore', () => {
    expect(publicNames(['ok', '_secret', 'Result'])).toEqual(['Result', 'ok'])
  })

  it('lockExports + allowlist', () => {
    const map = lockExports([
      ['.', 'dist/index.js'],
      ['./result', 'dist/result.js']
    ])
    expect(map['.']).toBe('dist/index.js')
    expect(isAllowedSubpath(map, '.')).toBe(true)
    expect(isAllowedSubpath(map, './result')).toBe(true)
    expect(isAllowedSubpath(map, './internal/x')).toBe(false)
  })
})
