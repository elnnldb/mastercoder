# Hardcore programmer alignment — DPI Pipeline

Not “learn to wiretap strangers.” **Own authorized DPI pipelines** — lossless
accept paths, exact parse spans, stream reassembly without inventing bytes,
inspect/classify/rewrite with checksum repair, TLS terminate **policy**, decrypt
only with authorized lab keys, AEAD egress, zero-copy stages, and explicit drop
metrics.

## Ethics wall

| Allowed | Forbidden |
|---------|-----------|
| Written auth + scope gates (fail-closed) | Unauthorized sniffing / wiretap recipes |
| Synthetic frame parse; explicit drop counters | Silent loss of accepted frames |
| TCP reassembly without inventing gap bytes | Payload fabrication for holes |
| HTTP parse then rewrite-on-copy | Mutating capture bytes before rewrite stage |
| Defensive IDS-like pattern/id match | Signature evasion / bypass cookbooks |
| TLS record header parse | TLS MITM attack kits / cert forge |
| Decrypt **AUTHORIZED LAB KEY ONLY** fixtures | Production interception without auth |
| AEAD seal/open teaching sketch | Crypto break / downgrade attacks |
| Decrypt allowlist by SNI/dest | Decrypt-everything defaults |
| PDU reject-not-truncate | Silent truncate of oversize PDUs |

## How the pieces fit

```
00 Ethics ──► 01 Ring ──► 02 Frame ──► 03 TCP ──► 04 HTTP ──► 05 Classify
        │
        └──── 06 Rules ──► 07 Rewrite ──► 08 Checksum ──► 09 TLS hdr ──► 10 Lab decrypt ──► 11 AEAD
                              │
         12 Policy ──► 13 Zero-copy ──► 14 Drop metrics ──► 15 Caps ──► 16 Delivery
```

| Concern | Modules | Expert bar |
|---------|---------|------------|
| Auth / fail-closed | 00, 12 | Teach written scope + deny default |
| Lossless accept | 01, 14, 15, 16 | Explicit drops; reject not truncate |
| Parse fidelity | 02–04, 09 | Exact spans; no silent truncate |
| Inspect / rewrite | 05–08 | Classify → match → Host rewrite → csum |
| Crypto boundaries | 09–12 | Header vs plaintext; lab key; allowlist |
| Pipeline shape | 13–16 | Borrow stages; metrics; goldens |

## Tooling

| Command | Purpose |
|---------|---------|
| `make lab 00-01` | Test one lab filter |
| `./scripts/run-lab.sh 00-01` | Same |
| `make test` / `cargo test --workspace --lib` | All modules |
| `make progress` | TRACK reminder |

## Capstones

See [`projects/README.md`](./projects/README.md).
