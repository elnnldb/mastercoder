/**
 * Lab 14-02 — WASM host contract (JS side)
 *
 * Real WASM is binary; here you implement the *host interface* and a
 * reference "module" that matches what a .wasm export object looks like.
 * Later you can swap in WebAssembly.instantiate.
 */

export type WasmExports = {
  /** write bytes into linear memory at offset; return bytes written */
  write(offset: number, bytes: Uint8Array): number
  /** checksum: sum of bytes in [offset, offset+len) mod 65536 */
  checksum(offset: number, len: number): number
  memory: { buffer: ArrayBuffer }
}

/** Create a fake wasm module with its own memory (e.g. 1 page = 64KiB) */
export function createFakeWasmModule(pageSize = 64 * 1024): WasmExports {
  // Linear memory mirrors WASM's ArrayBuffer-backed pages.
  const buffer = new ArrayBuffer(pageSize)
  const memory = { buffer }

  return {
    memory,
    write(offset: number, bytes: Uint8Array): number {
      new Uint8Array(buffer, offset, bytes.length).set(bytes)
      return bytes.length
    },
    checksum(offset: number, len: number): number {
      // Sum mod 65536 — classic 16-bit wrap used in tiny WASM demos.
      const view = new Uint8Array(buffer, offset, len)
      let sum = 0
      for (let i = 0; i < view.length; i++) sum = (sum + view[i]!) % 65536
      return sum
    }
  }
}

/**
 * Host helper: copy input into wasm memory at 0, return checksum via exports.
 */
export function checksumWithModule(mod: WasmExports, data: Uint8Array): number {
  mod.write(0, data)
  return mod.checksum(0, data.length)
}

/**
 * Optional real WASM path: compile a tiny module from bytes if provided.
 * For the lab, implement instantiateFromBytes using WebAssembly APIs
 * and expect exports.memory + exports.checksum if present; else throw.
 *
 * Minimal wat equivalent (conceptual): memory + checksum function.
 * Tests will pass a null bytes → throw TypeError for invalid input.
 */
export async function instantiateFromBytes(bytes: BufferSource | null): Promise<WebAssembly.Instance> {
  // Null/invalid input must fail loudly — real WASM APIs reject bad modules.
  if (bytes == null) throw new TypeError('invalid wasm bytes')
  const result = await WebAssembly.instantiate(bytes)
  return result.instance
}
