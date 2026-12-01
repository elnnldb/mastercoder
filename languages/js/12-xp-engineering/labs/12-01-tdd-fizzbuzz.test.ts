import { describe, expect, it } from 'vitest'
import { fizzbuzz, fizzbuzzRange } from './12-01-tdd-fizzbuzz'

describe('12-01 TDD fizzbuzz', () => {
  it('returns number as string', () => {
    expect(fizzbuzz(1)).toBe('1')
    expect(fizzbuzz(2)).toBe('2')
  })

  it('Fizz for multiples of 3', () => {
    expect(fizzbuzz(3)).toBe('Fizz')
    expect(fizzbuzz(6)).toBe('Fizz')
  })

  it('Buzz for multiples of 5', () => {
    expect(fizzbuzz(5)).toBe('Buzz')
    expect(fizzbuzz(10)).toBe('Buzz')
  })

  it('FizzBuzz for multiples of 15', () => {
    expect(fizzbuzz(15)).toBe('FizzBuzz')
    expect(fizzbuzz(30)).toBe('FizzBuzz')
  })

  it('range', () => {
    expect(fizzbuzzRange(1, 5)).toEqual(['1', '2', 'Fizz', '4', 'Buzz'])
  })
})
