# rag-acl-retriever

## Goal

Candidate docs → ACL filter → retrieve set

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Doc ACL with readers list; empty principal denied
- [ ] Filter candidates by `may_read` before retrieve
- [ ] Fail-closed: no ACL match → empty retrieve set
- [ ] Defensive / compliance / fail-closed IP gates only — no ACL-bypass recipes
- [ ] Host-testable sketches — fixtures/mocks only

## Depends

Modules 08.
