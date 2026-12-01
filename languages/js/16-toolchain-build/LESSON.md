# 16 — Toolchain & Compilation (beyond WASM)

WASM (module 14) is one compile target. Production JS ships through a **toolchain**.

## Pipeline

```
TS/TSX ──► typecheck (tsc) ──► transform (esbuild/SWC/Babel)
       ──► bundle (Vite/Rollup/webpack/esbuild)
       ──► minify + tree-shake
       ──► emit JS + CSS + assets + source maps
       ──► deploy / Electron pack
```

## Targets

| Concern | Knobs |
|---------|-------|
| Language level | `tsconfig.target`, `build.target` (es2020, chrome110, node20) |
| JSX | `react-jsx` automatic runtime |
| Module format | ESM for browsers/bundlers; CJS still for some Node |
| Polyfills | Prefer raising target over shipping core-js everywhere |
| dual package | `exports` with `import` + `require` (hazard: dual package hazard) |

## Tree-shaking

- Side-effectful modules break shaking (`"sideEffects": false` in libs — careful)
- Prefer `import { dig } from 'lib/dig'` or proper ESM named exports
- `lodash` vs `lodash-es` / per-method packages

## Multi-target reality (Electron)

- **main**: Node target, can use `fs`, native addons
- **preload**: tight bridge, minimal surface
- **renderer**: browser-like; no Node unless contextIsolation carefully designed

Ship three mental compile graphs, not one.

## What experts can answer

1. Why does prod miss a function that works in Vite dev? (target / polyfill / dead code)
2. Why does `require()` of your ESM-only package explode?
3. Why is the renderer bundle 4MB? (who imported what)
4. Why do stack traces say `index-abc123.js:1`? (missing source maps)


## Diagram

```text
source ──▶ parse/typecheck ──▶ transform ──▶ emit
  bundler/compiler · sourcemaps · tree-shake
```

## Labs

Model target negotiation, tree-shake reachability, dual `exports`, and an **Electron three-graph audit** (16-04): main / preload / renderer API allowlists + bridge uniqueness.

## Standards

**PRIMARY:** [ECMA-262](https://tc39.es/ecma262/) (ECMAScript Language Specification).
Track catalog: [REFERENCES.md](../REFERENCES.md).
