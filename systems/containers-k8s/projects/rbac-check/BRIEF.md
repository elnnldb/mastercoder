# rbac-check

## Goal

Check Role rules + RoleBinding subjects for a request

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Verb/resource/apiGroup match
- [ ] Subject User/SA match
- [ ] Namespace-scoped RoleBinding
- [ ] Deny by default
- [ ] **No** live cluster / Docker daemon required

## Depends

Module 13.
