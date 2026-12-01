import { describe, expect, it } from 'vitest'
import { compose, curry2, lower, pipe, slugify, trim } from './11-01-compose-pipe'

describe('11-01 compose/pipe', () => {
  it('compose and pipe', () => {
    const f = compose(slugify, lower, trim)
    expect(f('  Hello World  ')).toBe('hello-world')
    expect(pipe('  Hello World  ', trim, lower, slugify)).toBe('hello-world')
  })

  it('curry2', () => {
    const add = (a: number, b: number) => a + b
    expect(curry2(add)(2)(3)).toBe(5)
  })
})
