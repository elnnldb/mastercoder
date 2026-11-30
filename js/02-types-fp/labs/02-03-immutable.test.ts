import { describe, expect, it } from 'vitest'
import { addTag, removeUser, renameUser, type State } from './02-03-immutable'

const base: State = {
  selectedId: 'a',
  users: [
    { id: 'a', name: 'Ada', tags: ['admin'] },
    { id: 'b', name: 'Bob', tags: [] }
  ]
}

describe('02-03 immutable', () => {
  it('renameUser does not mutate', () => {
    const next = renameUser(base, 'a', 'Augusta')
    expect(next.users[0]?.name).toBe('Augusta')
    expect(base.users[0]?.name).toBe('Ada')
    expect(next.users[1]).toBe(base.users[1]) // structural sharing for untouched
  })

  it('addTag idempotent', () => {
    const once = addTag(base, 'b', 'dev')
    const twice = addTag(once, 'b', 'dev')
    expect(once.users[1]?.tags).toEqual(['dev'])
    expect(twice.users[1]?.tags).toEqual(['dev'])
    expect(base.users[1]?.tags).toEqual([])
  })

  it('removeUser', () => {
    const next = removeUser(base, 'a')
    expect(next.users.map((u) => u.id)).toEqual(['b'])
    expect(base.users).toHaveLength(2)
  })
})
