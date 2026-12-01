# 01 — MMIO registers

Register access is the language of peripherals. Wrong RMW or wrong access class
corrupts state silently — a W1C OR that clears a neighbor IRQ flag can drop
events until the next power cycle, and field teams will call it “flaky hardware.”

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
4. Read the access class column in the TRM before inventing “clever” helpers.

## Diagram

```text
  Register classes (one peripheral block)

  CTRL   [RW]   bit0 ENABLE | bit1 MODE | …
         read → current config
         write → new config (RMW: load, mask, store)

  STATUS [RO]   bit0 BUSY | bit1 READY | …
         hardware updates; CPU write ignored / undefined

  FLAGS  [W1C]  bit0 DONE | bit1 ERR | …
         write 1 clears that bit; write 0 leaves it
         BAD:  FLAGS |= DONE   (may clear ERR too if DONE was 1 in read)

  RMW pattern for RW:
    v = *CTRL;  v = (v & ~MASK) | BITS;  *CTRL = v;
```

## Labs

- `01-01` — RMW set / clear / toggle (`lab_01_01_rmw_bits.c`)
- `01-02` — RO vs RW vs W1C (`lab_01_02_ro_rw_w1c.c`)

```bash
make lab ID=01-01
```

## Checkpoint

1. Why RMW the full register width instead of writing a single byte “just for that field”?
2. What goes wrong if you `|=` a W1C flag bit using a previously read snapshot?
3. How should software treat a write to an RO status register?
4. When clearing IRQ flags, why prefer writing only the bits you intend to ack?
5. Where do you look up whether a bit is RW, RO, or W1C for a real MCU?

## Standards

- **PRIMARY:** Vendor TRM / ARM CMSIS (industry)
- See also track [REFERENCES.md](../REFERENCES.md)
