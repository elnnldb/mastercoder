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
  // TODO
  throw new Error('TODO: createFakeWasmModule')
}

/**
 * Host helper: copy input into wasm memory at 0, return checksum via exports.
 */
export function checksumWithModule(mod: WasmExports, data: Uint8Array): number {
  // TODO
  throw new Error('TODO: checksumWithModule')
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
  // TODO
  throw new Error('TODO: instantiateFromBytes')
}
