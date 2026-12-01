# rag-pipeline-sim

## Goal

Chunk → embed mock → cosine top-k → answer fixture

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Fixed + overlap chunking
- [ ] Fixture embedder with dim check
- [ ] Cosine top-k retrieve
- [ ] Host-only fixtures/mocks — no model download
- [ ] Host-testable sketches — fixtures/mocks only; no GPU training

## Depends

Modules 06, 07, 08.
