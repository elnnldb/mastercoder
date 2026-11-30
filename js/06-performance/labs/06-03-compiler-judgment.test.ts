import { describe, expect, it } from 'vitest'
import { primaryFix, type Scenario } from './06-03-compiler-judgment'

const base: Scenario = {
  id: 'x',
  expensiveChild: false,
  chattyParent: false,
  unstableProps: false,
  fatContext: false,
  listSize: 10,
  mainThreadMs: 1
}

describe('06-03 compiler judgment', () => {
  it('prioritizes off-main and virtualize', () => {
    expect(primaryFix({ ...base, mainThreadMs: 80, listSize: 5000 })).toBe(
      'move-work-off-main'
    )
    expect(primaryFix({ ...base, listSize: 5000 })).toBe('virtualize-list')
  })

  it('context and props before blind memo', () => {
    expect(primaryFix({ ...base, fatContext: true, expensiveChild: true })).toBe(
      'split-context'
    )
    expect(
      primaryFix({
        ...base,
        expensiveChild: true,
        chattyParent: true,
        unstableProps: true
      })
    ).toBe('stabilize-props')
  })

  it('compiler can handle stable expensive child', () => {
    expect(
      primaryFix({ ...base, expensiveChild: true, chattyParent: true })
    ).toBe('compiler-likely-handles')
  })
})
