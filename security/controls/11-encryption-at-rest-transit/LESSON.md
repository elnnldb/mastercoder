# 11 — Encryption at rest / transit

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.
All examples are **defensive** — secure coding, detection, hardening.

## Diagram

```text
  Client                         Server
    │  ClientHello                  │
    │──────────────────────────────►│
    │  ServerHello + Cert + Done │
    │◄──────────────────────────────│
    │  Finished / app keys          │
    │◄─────────────────────────────►│
```

## Labs

- `lab_11_01_rest_envelope` — At-rest envelope seal sketch
- `lab_11_02_transit_require_tls` — Transit TLS required gate

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab 11` or `cargo test 11-encryption-at-rest-transit/ -q`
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

- Primary: FIPS 140-3 / RFC 8446 / NIST SP 800-57
- Full map: [REFERENCES.md](../REFERENCES.md)
