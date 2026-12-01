# 05 — UART serial

UART is the debug lifeline. Ring buffers absorb burstiness; overrun/framing must be counted.

## Mental model

```
TX ring ← producer (main) ←→ consumer (ISR / hardware)
RX ring ← producer (ISR)  ←→ consumer (main)
overrun = producer faster than consumer with full buffer
```

## Labs

- `05-01` — Ring buffer TX/RX
- `05-02` — Overrun & framing errors

```bash
make lab ID=05-01
```

## Standards

- **PRIMARY:** EIA/TIA-232 concepts; vendor UART
- See also track [REFERENCES.md](../REFERENCES.md)
