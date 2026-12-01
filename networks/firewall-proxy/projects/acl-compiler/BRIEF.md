# acl-compiler

## Goal

Compile YAML-like policy IR into an ordered first-match ACL table with default deny

## Run

```bash
cd projects/acl-compiler
cargo test
```

Authorized lab / defensive config only — synthetic fixtures; no live firewall mutation.

## Acceptance

- [x] Tests with `cargo test`
- [x] Fail-closed / default-deny respected where applicable
- [x] Synthetic fixtures / policy data only — no bypass or live firewall mutation
- [x] Ethics: authorized lab / defensive config only

## Depends

Modules 01, 02, 14.
