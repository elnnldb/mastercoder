# 07 — Network / TLS hardening


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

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

- `lab_07_01_tls_policy` — TLS version/cipher policy
- `lab_07_02_hostname_pin_sketch` — Hostname verify sketch

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab 07` or `cargo test 07-network-tls-hardening-sketch/ -q`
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

- Primary: RFC 8446 / NIST SP 800-52 Rev. 2
- Full map: [REFERENCES.md](../REFERENCES.md)
