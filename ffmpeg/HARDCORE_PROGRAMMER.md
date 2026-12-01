# Hardcore programmer alignment — FFmpeg / media

Not “paste ffmpeg CLI.” **Own the pipeline** — demux vs decode, FourCC, NAL framing, MPEG-TS PSI, ISO BMFF boxes, AVCC/HVCC, ADTS, PTS/DTS, bitstream filters, filter graphs, hwaccel awareness, golden packets, partial parse, parser DoS caps, and CLI/probe parity.

## How the pieces fit

```
00 Mindset ──► 01 FourCC ──► 02 NAL framing ──► 03 MPEG-TS
        │
        └──── 04 ISO BMFF ──► 05 AVCC/HVCC ──► 06 ADTS ──► 07 PTS/DTS
                              │
              08 BSF ──► 09 Transcode ──► 10 libav ──► 11 filters
                              │
         12 hwaccel ──► 13 goldens ──► 14 partial ──► 15 DoS ──► 16 CLI
```

| Concern | Modules | Expert bar |
|---------|---------|------------|
| Pipeline roles | 00, 09, 10 | Demux≠decode; name the libav crate |
| Bitstream | 02, 05, 08 | Annex-B ↔ length-prefix without guessing |
| Containers | 03, 04 | Sync byte / box size lies fail closed |
| A/V timing | 07 | PTS≥DTS; rescale without float fog |
| Production | 14, 15, 16 | Need-more + caps + probe summary |

## Production use cases

| Use case | Failure mode | Module skill |
|----------|--------------|--------------|
| Remux MP4→TS | Wrong NAL framing | 02, 08 |
| Probe upload | Huge `size` → OOM | 15 |
| Player scrub | Ignoring DTS reorder | 07 |
| Transcode job | Odd dimensions / no graph | 09, 11 |
| Support ticket | CLI flags ≠ probe fields | 16 |

## Tooling

| Command | Purpose |
|---------|---------|
| `make lab ID=XX-YY` | Build + run one lab |
| `./scripts/run-lab.sh XX-YY` | Same |
| `make progress` | TRACK reminder |
| `make test` | All module labs |

Optional: `ffprobe -show_format -show_streams file` if installed — compare mentally with 16-01.

## Capstones

See [`projects/README.md`](./projects/README.md).
