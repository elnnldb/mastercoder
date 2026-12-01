# 09 — Transcode pipeline graph

Host-testable media/bitstream sketches in C11 — no ffmpeg binary required for the core suite.

A transcode pipeline is a graph of demux → decode → filter → encode → mux nodes. Wiring the wrong edges (or lying about lengths/params between nodes) drops A/V sync or produces unplayable files—the failure mode these host sketches make explicit without a live ffmpeg process.

## Diagram

```text
  input file
      │
      ▼
  ┌────────┐
  │ demux  │── packets ──►┌────────┐
  └────────┘              │ decode │
                          └───┬────┘
                              │ frames
                              ▼
                          ┌────────┐
                          │ filter │  (scale / resample / …)
                          └───┬────┘
                              │
                              ▼
                          ┌────────┐
                          │ encode │── packets ──►┌──────┐
                          └────────┘              │ mux  │──► output
                                                  └──────┘
```

## Labs

- `09-01` — transcode node graph
- `09-02` — encode params sketch

```bash
make lab ID=09-01
```

## Checkpoint

1. Can you explain the lab without scrolling?
2. What fails if length fields lie?

## Standards

- **PRIMARY:** FFmpeg transcoding pipeline (industry docs)
- See also track [REFERENCES.md](../REFERENCES.md)
