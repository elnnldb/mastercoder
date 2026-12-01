# 07 — DMA patterns

DMA moves bytes without the CPU. The hard part is **ownership**: who may touch
the buffer? In production, writing a buffer still owned by DMA yields silent
corruption; reading it early yields torn frames. Cache-incoherent CPUs make this
worse — you “fixed the driver” while the data cache still held stale lines.

## Mental model

```
CPU owns buffer → START DMA → hardware owns → COMPLETE → CPU owns again
```

## Rules that matter

1. Never mutate a buffer while DMA owns it; hand off with clear START/COMPLETE.
2. Completion lives in IRQ or polled status — race-proof the flag with memory barriers as required.
3. Align and place buffers where the DMA engine can reach (some SRAM banks only).
4. On cached cores: clean/invalidate around ownership transitions (or use non-cacheable regions).

## Diagram

```text
  Ownership timeline

  CPU:  [ fill buf ]────────────[ process buf ]────
                 \              /
                  START      COMPLETE (IRQ/flag)
                    \        /
  DMA:               [ HW transfer ]

  Double-buffer ping-pong:
    buf A: CPU fill → DMA TX → CPU fill → …
    buf B:     DMA TX → CPU fill → DMA TX → …
    handoff only on COMPLETE; never share mid-transfer

  Bad: CPU writes buf while DN bit still clear → corrupt stream
```

## Labs

- `07-01` — Buffer ownership handoff (`lab_07_01_buffer_handoff.c`)
- `07-02` — Completion flags (`lab_07_02_dma_completion.c`)

```bash
make lab ID=07-01
```

## Checkpoint

1. When is it legal for the CPU to write a DMA TX buffer again?
2. What goes wrong if main polls a completion flag without a proper memory barrier on some cores?
3. Why use ping-pong buffers instead of one shared buffer under continuous streaming?
4. What placement/alignment constraints might a DMA engine impose on buffers?
5. On a cached MCU, what must happen around ownership handoff?

## Standards

- **PRIMARY:** Vendor DMA controller documentation
- See also track [REFERENCES.md](../REFERENCES.md)
