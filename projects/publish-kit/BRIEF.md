# publish-kit

## Goal

Ship a tiny library locally (`npm pack` — public publish optional).

## Layout

```
projects/publish-kit/
  package.json          # exports, files, sideEffects, types
  src/index.ts
  src/*.test.ts
  dist/                 # build output
  README.md
  CHANGELOG.md
  LICENSE
```

## Acceptance

- [ ] `exports` with `import` + `types` (and `require` if dual)
- [ ] `sideEffects: false`
- [ ] `files` / pack contents exclude tests and src secrets
- [ ] `npm test` green
- [ ] `npm pack --dry-run` shows only intended files
- [ ] Semver policy documented in README
- [ ] Public API does not export `_`-prefixed internals

## Depends

16, 18. Good candidates to export: Result helpers or `safeHref`.
