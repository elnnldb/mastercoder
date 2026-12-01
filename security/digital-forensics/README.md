# Digital Forensics — hardcore **authorized** track

Become expert at **defender-side digital forensics** in Rust:
legal authority & RoE/scope gates, append-only custody, evidence-bag SHA-256,
raw/E01 *header* sketches, MBR/GPT fields, FAT/NTFS/ext metadata sketches,
MACB super-timeline, carving bounds, memory process/connection *structures*,
PCAP Ethernet/IP/TCP 5-tuple extract, browser/log catalogs, Volatility plugin
mental model, findings with confidence, and export hash-manifest seals —
all host-runnable (`cargo test --workspace --lib`) on **synthetic fixtures**.

## Ethics

**AUTHORIZED FORENSICS / DEFENSE ONLY.** No unauthorized live acquisition,
no real malware samples, no exploit PoCs. Fixtures are invented byte structures.

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)

```bash
cd mastercoder/security/digital-forensics
make lab 00-01
cargo test --workspace --lib
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [Ethics / authorization](./00-forensics-ethics-authorization/) | Legal authority + RoE fail-closed |
| 01 | [Chain of custody](./01-chain-of-custody/) | Append-only log + transfer gate |
| 02 | [Evidence bag hash](./02-evidence-bag-hash/) | SHA-256 digest + verify |
| 03 | [Disk image formats](./03-disk-image-formats-sketch/) | Raw meta + E01 header fields |
| 04 | [MBR / GPT](./04-partition-table-mbr-gpt-sketch/) | Signature + GPT header |
| 05 | [FAT dirent](./05-filesystem-fat-dirent-sketch/) | Short name + cluster |
| 06 | [NTFS MFT](./06-filesystem-ntfs-mft-sketch/) | FILE record header |
| 07 | [ext inode](./07-filesystem-ext-inode-sketch/) | Mode/size/blocks |
| 08 | [Super-timeline](./08-timeline-super-timeline/) | MACB → sorted events |
| 09 | [Carving sketch](./09-deleted-file-carving-sketch/) | Magic → footer/cap |
| 10 | [Memory processes](./10-memory-process-list-sketch/) | name/pid/ppid table |
| 11 | [Memory connections](./11-memory-network-connections-sketch/) | addr:port rows |
| 12 | [PCAP extract](./12-network-pcap-frame-extract/) | Eth/IP/TCP 5-tuple |
| 13 | [Browser artifacts](./13-browser-artifact-catalog/) | History/download/cookie |
| 14 | [Log normalize](./14-log-artifact-normalize/) | Syslog/EVTX → LogEvent |
| 15 | [Volatility model](./15-volatility-plugin-mental-model/) | Plugin → artifact kind |
| 16 | [Findings](./16-report-findings-structure/) | Id, refs, confidence |
| 17 | [Export integrity](./17-delivery-export-integrity/) | Manifest + seal gate |

## Rules

- Synthetic fixtures only; label them.
- Header/field sketches are **not** full filesystem drivers or E01 codecs.
- No unauthorized acquisition against systems you do not own.
