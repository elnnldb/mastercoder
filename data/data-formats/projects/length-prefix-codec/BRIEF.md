# length-prefix-codec

## Goal

Encode/decode + split stream with sticky buffer

## Acceptance

- [ ] `cargo test` green for the project crate (or documented harness)
- [ ] Bounded: no unbounded alloc from attacker lengths
- [ ] NeedMore vs Error distinguished where applicable

## Depends

Modules 00, 01, 14.
