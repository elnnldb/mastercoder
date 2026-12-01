# 04 — T=0 byte protocol

> **DEFENSIVE ONLY** — parse / validate / gate card-channel data. No cloning, relay, or SE key extraction.

## Mental model

Host façades model production SE channel formats with assertable failure modes.

## Diagram

```text
Host ──CAPDU──► Card
Card ──PB──► Host
  PB == INS  → ACK (send remaining data)
  PB == ~INS → ACK (send next byte only)
  PB == 60   → NULL (wait)
  PB == SW1  → then SW2
```

## Labs

- `04-01` — classify procedure bytes
- `04-02` — T=0 state machine sketch

```bash
./scripts/run-lab.sh 04-01
```

## Common Mistakes

Treating NULL as error; missing SW2; confusing ACK with SW1.

## Checkpoint

1. What invariant does this module enforce?
2. What fails closed under hostile/partial input?
3. How does it connect to the next module?
4. Which production incident class does this prevent?

## Production depth

Named failure modes and assertable gates before ship.

## Standards

- **PRIMARY:** ISO/IEC 7816-3 T=0 procedure bytes
- See also track [REFERENCES.md](../REFERENCES.md)
