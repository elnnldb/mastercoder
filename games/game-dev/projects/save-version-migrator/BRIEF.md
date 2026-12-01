# save-version-migrator

## Goal

Versioned SAVE header + v1→v2 migrate

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Magic + version + payload_len header (serde-free)
- [ ] Migrate v1 payload → current schema
- [ ] Reject unknown magic / unsupported versions
- [ ] Host-only

## Depends

Modules 16.
