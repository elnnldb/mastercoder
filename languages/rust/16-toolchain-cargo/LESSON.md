# 16 — Toolchain & Cargo

Shipping Rust is a Cargo skill: features, build scripts, profiles, MSRV.

## Mental model

```
Cargo.toml features → cfg gating → optional deps
build.rs → OUT_DIR codegen / link flags
profiles → opt-level, LTO, strip, debuginfo
```

## Decisions

| Knob | When |
|------|------|
| Features | Optional backends; keep default lean |
| `build.rs` | Probe OS, generate version, bindgen |
| LTO | Release size/perf; cost = link time |
| strip | Smaller binaries; worse native backtraces |


## Diagram

```text
Cargo.toml ──▶ cargo build/test/clippy
  features · workspaces · profiles
```

## Labs

- `16-01` — Backend switch (feature mindset)
- `16-02` — Semver string codegen sketch
- `16-03` — Profile decision answers

## Checkpoint

1. What belongs in default features vs opt-in?
2. When does fat LTO hurt more than it helps?

## Standards

**PRIMARY:** [The Rust Reference](https://doc.rust-lang.org/reference/).
Track catalog: [REFERENCES.md](../REFERENCES.md).
