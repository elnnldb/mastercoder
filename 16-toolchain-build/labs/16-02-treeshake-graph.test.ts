import { describe, expect, it } from 'vitest'
import { deadCode, reachable } from './16-02-treeshake-graph'

describe('16-02 treeshake graph', () => {
  const modules = [
    { id: 'entry', imports: ['a', 'b'], sideEffects: false },
    { id: 'a', imports: ['c'], sideEffects: false },
    { id: 'b', imports: [], sideEffects: true },
    { id: 'c', imports: [], sideEffects: false },
    { id: 'dead', imports: ['c'], sideEffects: false }
  ]

  it('reachable from entry', () => {
    expect([...reachable('entry', modules)].sort()).toEqual(['a', 'b', 'c', 'entry'])
  })

  it('deadCode', () => {
    expect(deadCode('entry', modules)).toEqual(['dead'])
  })
})
