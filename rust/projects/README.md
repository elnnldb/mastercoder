# Capstones

Scaffold these after the module floor they depend on. Each should be a small crate under this folder with its own tests (standalone `Cargo.toml` — not a workspace member by default).

| Project | Proves | Depends |
|---------|--------|---------|
| [`mini-runtime`](./mini-runtime/BRIEF.md) | Futures, wakers, `block_on` | 09 |
| [`lockfree-queue`](./lockfree-queue/BRIEF.md) | Atomics + concurrent DS | 08, 10 |
| [`cli-kit`](./cli-kit/BRIEF.md) | clap + errors + tracing | 06, 12, 15 |
| [`domain-kit`](./domain-kit/BRIEF.md) | SOLID + FP domain (no I/O in core) | 11, 13 |
| [`observability-kit`](./observability-kit/BRIEF.md) | tracing + error mapping | 06, 15 |
| [`publish-crate`](./publish-crate/BRIEF.md) | crates.io-ready API lock | 16, 18 |

## Definition of expert

Teach checkpoint questions, all labs green, ≥3 capstones with tests — including **`publish-crate`** or `domain-kit`, plus one concurrency/async capstone.
