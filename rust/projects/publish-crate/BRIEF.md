# publish-crate

## Goal

API-locked library ready for `cargo publish --dry-run`.

## Layout

```
projects/publish-crate/
  Cargo.toml
  README.md
  LICENSE
  src/lib.rs
  src/sealed.rs
  tests/public_api.rs
```

## Acceptance

- [ ] Minimal `pub` surface; internals not reachable
- [ ] Semver-conscious changelog note (BREAKING / feat / fix)
- [ ] `license`, `readme`, `repository`, sensible `exclude`
- [ ] `cargo publish --dry-run` succeeds
- [ ] docs.rs-friendly default features

## Non-goals

Actually publishing to crates.io from this track.

## Depends

Modules 16, 18.
