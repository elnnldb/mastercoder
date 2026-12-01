# constraint-validator-gen

## Goal

Generate SIZE/RANGE helpers + reject oversized caps.

## Acceptance

- [ ] `cargo test` green for the project crate (or documented harness)
- [ ] Shared IR — do not parse schema inside each emitter
- [ ] Encoding rule attached explicitly where wire stubs appear
- [ ] Defensive caps on SIZE / nesting where constraints are generated
- [ ] Document that production uses asn1c / protoc / OpenAPI Generator

## Depends

Modules 09, 14.
