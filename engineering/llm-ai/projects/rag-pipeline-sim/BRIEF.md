# rag-pipeline-sim

## Goal

Chunk → embed mock → cosine top-k → answer fixture

## Run

```bash
cd projects/rag-pipeline-sim
cargo test
```

Host-only fixtures/mocks — no model download / GPU training.

## Acceptance

- [x] Tests with `cargo test`
- [x] Fixed + overlap chunking
- [x] Fixture embedder with dim check
- [x] Cosine top-k retrieve
- [x] Host-only fixtures/mocks — no model download
- [x] Host-testable sketches — fixtures/mocks only; no GPU training

## Depends

Modules 06, 07, 08.
