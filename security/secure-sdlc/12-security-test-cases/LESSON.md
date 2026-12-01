# 12 — Security test cases

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.
All examples are **defensive** — Secure SDLC gates, reviews, and response — never exploit kits.

## Diagram

```text
  Principal / Subject
       │  credentials / assertion
       ▼
  Identity provider ──► token / session
       │
       ▼
  Policy engine (RBAC / ABAC)
       │ allow / deny
       ▼
  Resource
```

## Labs

- `lab_12_01_negative_tests` — Negative tests as first-class
- `lab_12_02_authz_deny_suite` — Authz deny suite

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab 12` or `cargo test -p` for this crate.
3. Study implementations + comments line by line.
4. Wipe function/method bodies (keep signatures + tests).
5. Reimplement blind until green; explain aloud.
6. 48h later: HARD MODE redo.

## Common Mistakes

- Treating SDLC checklists as paperwork instead of enforceable gates.
- Scanning without fail-closed policy (HIGH still merges).
- Confusing this lifecycle track with raw control drills in `../controls/`.

## Extra Credit / Hard Mode

Delete every lab body in this module. Rebuild from the test contracts only.

## Standards

- Primary: OWASP ASVS / OWASP WSTG
- Full map: [REFERENCES.md](../REFERENCES.md)
