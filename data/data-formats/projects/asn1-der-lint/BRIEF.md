# asn1-der-lint

## Goal

BER parse + DER strict checks

## Acceptance

- [ ] `cargo test` green for the project crate (or documented harness)
- [ ] Bounded: no unbounded alloc from attacker lengths
- [ ] NeedMore vs Error distinguished where applicable

## Depends

Modules 06, 07.
