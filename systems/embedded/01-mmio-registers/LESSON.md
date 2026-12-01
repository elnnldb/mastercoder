# 01 — MMIO registers

Register access is the language of peripherals. Wrong RMW or wrong access class
corrupts state silently.

## Mental model

```
CPU load/store  ↔  peripheral register
RO  = status hardware updates
RW  = configuration
W1C = write-1-to-clear flags (IRQ ack pattern)
```

## Rules that matter

1. Always RMW with the **full** width unless the datasheet says otherwise.
2. Do not "set bits" on a W1C flag register by OR-assigning casually — you may clear neighbors.
3. RO writes must be ignored by your mental model (and often by hardware).

## Labs

- `01-01` — RMW set / clear / toggle
- `01-02` — RO vs RW vs W1C

```bash
make lab ID=01-01
```

## Standards

- **PRIMARY:** Vendor TRM / ARM CMSIS (industry)
- See also track [REFERENCES.md](../REFERENCES.md)
