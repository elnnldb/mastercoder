# 07 — DMA patterns

DMA moves bytes without the CPU. The hard part is **ownership**: who may touch the buffer?

## Mental model

```
CPU owns buffer → START DMA → hardware owns → COMPLETE → CPU owns again
```

## Labs

- `07-01` — Buffer ownership handoff
- `07-02` — Completion flags

```bash
make lab ID=07-01
```

## Standards

- **PRIMARY:** Vendor DMA controller documentation
- See also track [REFERENCES.md](../REFERENCES.md)
