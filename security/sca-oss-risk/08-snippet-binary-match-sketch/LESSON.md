# 08 — Snippet/binary match sketch

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production scanners, binary match engines, or ASPM platforms.

**DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.**

Host-testable SCA / OSS-risk product engineering in Rust (fixtures/mocks).
Outcome: Hash/ngram hit against synthetic OSS corpus.

## Mental model

Snippet/binary match sketch.

## Diagram

```text
  candidate bytes/lines
         |
         v
  hash / n-gram
         |
         v
  hit vs synthetic OSS KB
```

## Labs

- `08-01` — Hash corpus hit (`lab_08_01_hash_corpus_hit`)
- `08-02` — N-gram corpus hit (`lab_08_02_ngram_corpus_hit`)

```bash
make lab 08-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
