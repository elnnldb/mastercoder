# offline-sync

## Goal

Local queue + sync with per-item outcomes and stale-generation guards.

## Depends on

09–11, 15

## Acceptance

- [ ] Repository port + memory/file adapter (11-01, 10-01)
- [ ] Batch sync returns per-item ok/fail (15-02)
- [ ] Stale guard ignores late results (15-01)
- [ ] Retry budget with cap (15-03)
- [ ] Tests without Flutter UI where possible

## Non-goals

CRDT, multi-device conflict UI.
