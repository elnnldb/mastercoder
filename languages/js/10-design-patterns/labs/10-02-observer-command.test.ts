import { describe, expect, it, vi } from 'vitest'
import { CommandStack, Observable, setValueCommand } from './10-02-observer-command'

describe('10-02 observer + command', () => {
  it('notifies subscribers', () => {
    const obs = new Observable(1)
    const spy = vi.fn()
    const unsub = obs.subscribe(spy)
    obs.set(2)
    expect(spy).toHaveBeenCalledWith(2)
    unsub()
    obs.set(3)
    expect(spy).toHaveBeenCalledTimes(1)
  })

  it('undo/redo', () => {
    const obs = new Observable('a')
    const stack = new CommandStack()
    stack.run(setValueCommand(obs, 'b'))
    stack.run(setValueCommand(obs, 'c'))
    expect(obs.get()).toBe('c')
    stack.undo()
    expect(obs.get()).toBe('b')
    stack.undo()
    expect(obs.get()).toBe('a')
    stack.redo()
    expect(obs.get()).toBe('b')
  })
})
