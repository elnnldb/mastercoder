# 18 — Library Delivery (npm & friends)

Shipping an app ≠ shipping a **library**. Experts design packages others can depend on for years.

## Package surface

```
my-lib/
  package.json          # name, version, exports, files, sideEffects, peerDeps
  dist/                 # compiled output only (or publish-from-dist)
  src/                  # not always published
  README.md
  LICENSE
  CHANGELOG.md
```

## package.json that matters

| Field | Why |
|-------|-----|
| `name` / `version` | semver contract |
| `exports` | modern entrypoints; block deep imports if desired |
| `files` / `.npmignore` | do not publish tests, `.env`, source maps accidentally (or do ship maps) |
| `peerDependencies` | react as peer — avoid duplicate Reacts |
| `sideEffects` | enable consumer tree-shaking |
| `types` / `typesVersions` | TS consumers |
| `engines` | node version floor |
| `publishConfig.access` | scoped public packages |

## Semver

- **MAJOR** breaking API/types
- **MINOR** additive, backward compatible
- **PATCH** fixes

For TypeScript: narrowing public types can be breaking. Treat exported types as API.

## Dual publish

- ESM-first; add CJS only if you must support `require`
- Avoid dual package hazard (same logical module loaded twice) — module 16
- Use `tsup` / `unbuild` / `vite lib` mode for emit

## API design for libraries

- Small stable surface; mark experimental clearly
- Do not export internals accidentally (`exports` + explicit `index.ts`)
- Prefer pure functions + peer React for hooks packages
- Document peer deps and minimum React version

## Release discipline

- Changelog (Keep a Changelog)
- Tag `vX.Y.Z`
- CI: test → build → `npm publish --provenance` (where available)
- Never publish from dirty tree with secrets


## Diagram

```text
src ──▶ build/bundle ──▶ npm publish
                 │                │
              package.json      exports map
              semver            (CJS/ESM)
```

## Labs

Semver classify, build a valid package manifest, and compute public export graph.

## Standards

**PRIMARY:** [ECMA-262](https://tc39.es/ecma262/) (ECMAScript Language Specification).
Track catalog: [REFERENCES.md](../REFERENCES.md).
