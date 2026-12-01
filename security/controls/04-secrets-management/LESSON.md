# 04 — Secrets management

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.
All examples are **defensive** — secure coding, detection, hardening.

## Diagram

```text
  app ── request ──► secrets engine / HSM
                         │
                         ▼
                    lease + TTL + secret
                         │
              renew ─────┼───── revoke
                         ▼
                      expire
```

## Labs

- `lab_04_01_secret_redact` — Secret redaction
- `lab_04_02_env_secret_load` — Env secret load (no leak)

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab 04` or `cargo test 04-secrets-management/ -q`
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

- Primary: OWASP ASVS / NIST SP 800-57 / CWE-798
- Full map: [REFERENCES.md](../REFERENCES.md)
