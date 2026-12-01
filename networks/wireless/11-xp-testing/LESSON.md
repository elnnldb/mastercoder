# 11 — XP / testing

Golden PDUs and APDUs freeze contracts.

## Diagram

```text
  Golden ADV
       │
       ▼
  Golden APDU
```

## Labs

- `11-01` — Golden ADV
- `11-02` — Golden APDU

```bash
make lab ID=11-01
```

## Checkpoint

1. Why golden hex?
2. SELECT then GET DATA order?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** Industry practice (golden PDU tests)
- See also track [REFERENCES.md](../REFERENCES.md)
