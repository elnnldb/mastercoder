import { describe, expect, it } from 'vitest'
import {
  checksumWithModule,
  createFakeWasmModule,
  instantiateFromBytes
} from './14-02-wasm-host'

describe('14-02 wasm host', () => {
  it('fake module checksum', () => {
    const mod = createFakeWasmModule()
    const data = new Uint8Array([1, 2, 3, 4])
    expect(checksumWithModule(mod, data)).toBe(10)
    // ensure memory was written
    expect(new Uint8Array(mod.memory.buffer, 0, 4)).toEqual(data)
  })

  it('instantiateFromBytes rejects null', async () => {
    await expect(instantiateFromBytes(null)).rejects.toThrow()
  })
})
