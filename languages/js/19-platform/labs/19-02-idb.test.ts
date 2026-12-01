import { describe, expect, it, vi } from 'vitest'
import { createMemoryKv, getOrSet } from './19-02-idb'

describe('19-02 idb kv', () => {
  it('kv basics', async () => {
    const kv = createMemoryKv()
    await kv.set('a', { n: 1 })
    expect(await kv.get('a')).toEqual({ n: 1 })
    expect(await kv.keys()).toEqual(['a'])
    await kv.delete('a')
    expect(await kv.get('a')).toBeUndefined()
    await kv.set('b', 1)
    await kv.clear()
    expect(await kv.keys()).toEqual([])
  })

  it('getOrSet caches', async () => {
    const kv = createMemoryKv()
    const compute = vi.fn(async () => 42)
    expect(await getOrSet(kv, 'x', compute)).toBe(42)
    expect(await getOrSet(kv, 'x', compute)).toBe(42)
    expect(compute).toHaveBeenCalledTimes(1)
  })

  it('getOrSet does not cache failures', async () => {
    const kv = createMemoryKv()
    const compute = vi
      .fn()
      .mockRejectedValueOnce(new Error('fail'))
      .mockResolvedValueOnce(7)
    await expect(getOrSet(kv, 'y', compute)).rejects.toThrow('fail')
    expect(await getOrSet(kv, 'y', compute)).toBe(7)
    expect(compute).toHaveBeenCalledTimes(2)
  })
})
