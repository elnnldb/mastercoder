# 05 — UART serial

UART is the debug lifeline. Ring buffers absorb burstiness; overrun/framing must
be counted. In the field, a logging flood without backpressure drops console
lines that would have explained the crash — or worse, silently loses protocol
bytes while the app assumes every frame arrived intact.

## Mental model

```
TX ring ← producer (main) ←→ consumer (ISR / hardware)
RX ring ← producer (ISR)  ←→ consumer (main)
overrun = producer faster than consumer with full buffer
```

## Rules that matter

1. ISR owns hardware FIFO; main owns protocol parsing — hand off via rings.
2. Count overrun, framing, and parity; never pretend drops did not happen.
3. Size rings for burst peak, not average rate; document drop policy.
4. Disable TX IRQ when the ring is empty; re-enable when data is queued.

## Diagram

```text
  TX path                         RX path
  --------                        --------
  main push → [TX ring] → ISR/HW  HW/ISR → [RX ring] → main pop
                 │                           │
                 └─ full? wait/drop          └─ full? OVERUN++

  Frame on wire (async):
    | START | D0..D7 | [P] | STOP |
              baud mismatches → framing error
              FIFO not drained → overrun

  Ring indices (mod N):
    head = write, tail = read
    empty: head==tail   full: (head+1)%N == tail  (one slot wasted)
```

## Labs

- `05-01` — Ring buffer TX/RX (`lab_05_01_ring_tx_rx.c`)
- `05-02` — Overrun & framing errors (`lab_05_02_overrun_framing.c`)

```bash
make lab ID=05-01
```

## Checkpoint

1. Who is the producer and consumer on the RX ring versus the TX ring?
2. What does overrun mean, and what should firmware do when it happens?
3. How does a framing error typically arise on an async UART link?
4. Why leave one slot empty in a classic single-producer/single-consumer ring?
5. When should the TX empty interrupt be disabled?

## Standards

- **PRIMARY:** EIA/TIA-232 concepts; vendor UART
- See also track [REFERENCES.md](../REFERENCES.md)
