# 16 — Crash symbolicate façade

> **FIDELITY:** Teaching sketch / host façade — synthetic dSYM-like address tables; **not** Apple `atos` / real DWARF dSYM parsing.

Raw crash addresses without a symbol map turn production triage into guesswork.

## Mental model

- Build a synthetic dSYM-like table: address → symbol.
- Symbolicate frame lists; unknown addresses fall back to hex.

## Diagram

```text
  crash frames:  0x1000  0x2000  0x9999
                     │       │       │
                     ▼       ▼       ▼
               dSYM table lookup
                     │       │       │
                     ▼       ▼       ▼
            ViewDidLoad  fetch   0x9999
```

## Labs

- `16-01` — Synthetic dSYM address→symbol table
- `16-02` — Symbolicate frame list with hex fallback

```bash
./scripts/run-lab.sh 16-01
./scripts/run-lab.sh 16-02
```

## Checkpoint

1. What does the table store as the key?
2. What happens for an unmapped address?
3. Why is this marked FIDELITY / façade?

## Standards

**PRIMARY:** Apple crash reporting / dSYM docs (industry); [App Store Review Guidelines](https://developer.apple.com/app-store/review/guidelines/) delivery context.
Track catalog: [REFERENCES.md](../REFERENCES.md).
