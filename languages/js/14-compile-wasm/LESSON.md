# 14 — Compilation, Tooling & WASM

“JavaScript” in production is a **pipeline**: source → transform → bundle → ship.

## TypeScript compiler (`tsc`)

- Erases types; emits JS (or just typechecks with `noEmit`)
- `strict`, `noUncheckedIndexedAccess`, `exactOptionalPropertyTypes` catch real bugs
- Project references for monorepos
- You already run mental `tsc` every save — own `tsconfig` like a pro

## Bundlers & transforms

| Tool | Role |
|------|------|
| Vite / esbuild / Rollup / webpack | bundle, tree-shake, code-split |
| SWC / Babel | syntax transform (JSX, older targets) |
| React Compiler (optional) | auto-memo where safe |

Know **what runs in Electron main vs renderer** (different targets, no Node builtins in renderer unless polyfilled).

## Module systems

- ESM (`import`/`export`) is the present
- CJS `require` still appears in Node tooling — know interop pain (`default` vs namespace)
- `type: module` in package.json matters

## Source maps

Map minified/bundled frames back to TS. Required for production error logging.

## WebAssembly (WASM)

Use when:

- CPU-heavy crypto/image/parsing beats JS
- Reusing Rust/C/C++/Go libraries in the browser or Node
- Need near-native loops with linear memory

### Mental model

```
Rust/C/… ──compile──► .wasm  (+ JS glue)
JS/TS calls exports; memory is a shared ArrayBuffer (usually)
```

Toolchains: `wasm-pack` (Rust), Emscripten (C/C++), AssemblyScript (TS-like → WASM).

### Constraints

- No direct DOM from WASM (talk through JS)
- Crossing the JS↔WASM boundary has cost — batch work
- Debugging harder; keep algorithms testable in JS first when learning

## Lab focus

- Tiny compile-aware utilities (target feature detection, sourcemap line math awareness)
- A **WASM-shaped** interface: JS host + “module” exports (simulated if no rustc) so you learn the contract; optional real WASM if toolchain present

## Next

Module **16 — Toolchain & Build** covers the rest of production compilation: targets, tree-shaking, dual `exports`, Electron multi-graph — not only WASM.


## Diagram

```text
TS/JS ──▶ bundler/tsc ──▶ JS
Rust/C ──▶ wasm ──▶ WebAssembly.instantiate
  glue JS bridges memory / exports
```

## Standards

**PRIMARY:** [ECMA-262](https://tc39.es/ecma262/) (ECMAScript Language Specification).
Track catalog: [REFERENCES.md](../REFERENCES.md).
