# 03 — Authn / authz / sessions

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.
All examples are **defensive** — secure coding, detection, hardening.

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

- `lab_03_01_password_verify` — Timing-safe password verify
- `lab_03_02_rbac_session` — RBAC + session gate

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab 03` or `cargo test 03-authn-authz-sessions/ -q`
3. Study implementations + comments line by line.
4. Wipe function/method bodies (keep signatures + tests).
5. Reimplement blind until green; explain aloud.
6. 48h later: HARD MODE redo.

## Common Mistakes

- Skimming green tests without reconstructing the design.
- Treating allowlists as optional.
- Logging secrets “just for debug.”

## Extra Credit / Hard Mode

Delete every lab body in this module. Rebuild from the test contracts only.

## Standards

- Primary: OWASP ASVS V2/V4 / NIST SP 800-63B
- Full map: [REFERENCES.md](../REFERENCES.md)
