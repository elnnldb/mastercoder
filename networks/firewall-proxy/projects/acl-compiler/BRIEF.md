# acl-compiler

## Goal

Compile YAML-like policy IR into an ordered first-match ACL table with default deny

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Fail-closed / default-deny respected where applicable
- [ ] Synthetic fixtures / policy data only — no bypass or live firewall mutation
- [ ] Ethics: authorized lab / defensive config only

## Depends

Modules 01, 02, 14.
