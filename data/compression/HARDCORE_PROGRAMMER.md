# Hardcore programmer alignment — Compression

Not “call gzip.” **Own the tradeoffs** — ratio vs CPU vs memory, entropy codes, LZ windows, DEFLATE block types, zlib/gzip wrappers, integrity, streaming, defensive size caps, and a shippable codec API.

## How the pieces fit

```
00 Mindset ──► 01 RLE ──► 02 Huffman ──► 03 Canonical
        │
        └──── 04 LZ77 ──► 05 LZSS ──► 06 DEFLATE blocks
                              │
                    07 zlib ──► 08 gzip
                              │
         09 dict ──► 10 CRC ──► 11 streaming ──► 12 sniff
                              │
              13 goldens ──► 14 bomb caps ──► 15 codec API
```

| Concern | Modules | Expert bar |
|---------|---------|------------|
| Tradeoffs | 00 | Predict ratio/speed without measuring twice |
| Entropy | 02, 03 | Build + canonicalize Huffman |
| Dictionary | 04, 05, 09 | Window match + presets |
| Wire formats | 06, 07, 08, 12 | Parse headers/blocks against RFCs |
| Integrity | 10 | CRC-32 / Adler awareness |
| Production | 11, 14, 15 | Stream + caps + stable API |

## Production use cases

| Use case | Failure mode | Module skill |
|----------|--------------|--------------|
| Log archive | CPU pegged for tiny gain | 00 |
| HTTP body | Wrong Content-Encoding sniff | 08, 12 |
| Firmware image | Corrupt silently | 10 |
| Untrusted upload | Expansion DoS | 14 |
| Shared crate | Unstable public surface | 15 |

## Tooling

| Command | Purpose |
|---------|---------|
| `make lab 00-01` | Test one lab filter |
| `./scripts/run-lab.sh 00-01` | Same |
| `make test` / `cargo test --workspace --lib` | All modules |
| `make progress` | TRACK reminder |

## Capstones

See [`projects/README.md`](./projects/README.md).
