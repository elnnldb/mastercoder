import { describe, expect, it } from 'vitest'
import { createCat, createDict, createDog, hasOwn } from './00-03-prototypes'

describe('00-03 prototypes', () => {
  it('dog speaks via shared prototype method', () => {
    const a = createDog('Rex')
    const b = createDog('Spot')
    expect(a.speak()).toBe('Woof, I am Rex')
    expect(b.speak()).toBe('Woof, I am Spot')
    expect(Object.getPrototypeOf(a)).toBe(Object.getPrototypeOf(b))
    expect(Object.hasOwn(a, 'speak')).toBe(false)
  })

  it('cat overrides speak', () => {
    const c = createCat('Whiskers')
    expect(c.speak()).toBe('Meow, I am Whiskers')
  })

  it('hasOwn distinguishes own vs inherited', () => {
    const o = Object.create({ inherited: 1 })
    o.own = 2
    expect(hasOwn(o, 'own')).toBe(true)
    expect(hasOwn(o, 'inherited')).toBe(false)
  })

  it('createDict has null prototype', () => {
    const d = createDict<number>()
    d['toString'] = 1
    expect(d['toString']).toBe(1)
    expect(Object.getPrototypeOf(d)).toBe(null)
  })
})
