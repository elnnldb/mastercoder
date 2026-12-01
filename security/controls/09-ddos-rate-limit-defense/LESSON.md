# 09 — DDoS / rate-limit defense

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.
All examples are **defensive** — secure coding, detection, hardening.

## Diagram

```text
  request (method + path + headers)
       │
       ▼
  route table (priority / specificity)
       │
       ▼
  plugin chain → upstream
```

## Labs

- `lab_09_01_token_bucket` — Token-bucket rate limit
- `lab_09_02_ip_throttle` — Per-IP throttle

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab 09` or `cargo test 09-ddos-rate-limit-defense/ -q`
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

- Primary: NIST SP 800-53 Rev. 5 SC-5
- Full map: [REFERENCES.md](../REFERENCES.md)
