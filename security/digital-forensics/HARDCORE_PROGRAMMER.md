# Hardcore programmer alignment — Digital forensics

Not “grab disks in the wild.” **Own authorized forensics** — legal authority & RoE, custody, hashing, imaging *models*, partition/FS metadata sketches, timeline, carving bounds, memory artifact *structures*, PCAP field extract, browser/log catalogs, Volatility mental model, findings, and sealed exports.

## Ethics wall

| Allowed | Forbidden |
|---------|-----------|
| Synthetic fixtures / invented structures | Real malware samples |
| Custody, hashing, imaging *models* | Unauthorized live acquisition |
| FS/memory/PCAP *field* sketches | Exploit PoCs / attack recipes |
| Reports + export integrity seals | Out-of-scope evidence collection |

## How the pieces fit

```
00 Ethics/RoE ──► 01 Custody ──► 02 Bag hash
        │
        └──── 03 Image ──► 04 MBR/GPT ──► 05 FAT ──► 06 NTFS ──► 07 ext
                              │
         08 Timeline ──► 09 Carve ──► 10 Mem procs ──► 11 Mem net
                              │
         12 PCAP ──► 13 Browser ──► 14 Logs ──► 15 Volatility map
                              │
         16 Findings ──► 17 Export seal
```

| Concern | Modules | Expert bar |
|---------|---------|------------|
| Authority | 00, 17 | Fail-closed RoE + sealed export |
| Integrity | 01, 02, 17 | Custody + digests + manifest |
| Media triage | 03–07 | Headers/fields on fixtures |
| Reconstruction | 08–09 | Timeline + bounded carve |
| Volatile / net | 10–12 | Process/conn/PCAP structures |
| Artifacts / report | 13–16 | Catalog → normalize → finding |

## Tooling

| Command | Purpose |
|---------|---------|
| `make lab 00-01` | Test one lab filter |
| `./scripts/run-lab.sh 00-01` | Same |
| `make test` / `cargo test --workspace --lib` | All modules |
| `make progress` | TRACK reminder |

## Capstones

See [`projects/README.md`](./projects/README.md).
