# 12 — Delivery card-channel gate

> **DEFENSIVE ONLY** — parse / validate / gate card-channel data. No cloning, relay, or SE key extraction.

## Mental model

Host façades model production SE channel formats with assertable failure modes.

## Diagram

```text
select(transport) ∈ {ISO,SWP,SPI,UART,GPI}
require valid CAPDU before send()
fail closed on partial readiness flags
```

## Labs

- `12-01` — transport select
- `12-02` — valid APDU required before send

```bash
./scripts/run-lab.sh 12-01
```

## Common Mistakes

Sending without APDU validate; unknown transport; partial gate flags.

## Checkpoint

1. What invariant does this module enforce?
2. What fails closed under hostile/partial input?
3. How does it connect to the next module?
4. Which production incident class does this prevent?

## Production depth

Named failure modes and assertable gates before ship.

## Standards

- **PRIMARY:** Track delivery: transport + APDU readiness
- See also track [REFERENCES.md](../REFERENCES.md)
