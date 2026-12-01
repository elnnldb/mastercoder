# Compression Master — hardcore track

Become expert at **data compression in Rust**: ratio/speed tradeoffs → RLE → Huffman → canonical codes → LZ77/LZSS → DEFLATE block mental model (RFC 1951) → zlib (RFC 1950) → gzip members (RFC 1952) → dictionaries → CRC → streaming inflate sketch → format sniff → golden vectors → zip-bomb size caps → codec API delivery — all host-runnable (`cargo test --workspace --lib`).

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)

```bash
cd mastercoder/compression
make lab 00-01
cargo test --workspace --lib
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [mindset](./00-compression-mindset/) | Ratio / speed / CPU |
| 01 | [rle](./01-rle/) | Run-length encode/decode |
| 02 | [huffman-tree](./02-huffman-tree/) | Build tree + codes |
| 03 | [canonical](./03-canonical-huffman/) | Canonical code assign |
| 04 | [lz77](./04-lz77-window/) | Window match tokens |
| 05 | [lzss](./05-lzss-sketch/) | Flag+literal/backref |
| 06 | [deflate blocks](./06-deflate-blocks-mental/) | RFC 1951 structure |
| 07 | [zlib](./07-zlib-wrapper/) | RFC 1950 CMF/FLG/Adler |
| 08 | [gzip](./08-gzip-members/) | RFC 1952 members |
| 09 | [dictionary](./09-dictionary-preset/) | Preset dict id |
| 10 | [crc](./10-integrity-crc/) | CRC-32 |
| 11 | [streaming](./11-streaming-inflate-sketch/) | Chunked inflate sketch |
| 12 | [sniff](./12-format-sniff/) | Magic gzip/zlib/raw |
| 13 | [goldens](./13-xp-golden-vectors/) | Table-driven vectors |
| 14 | [bomb awareness](./14-security-zip-bomb-awareness/) | Defensive size caps |
| 15 | [delivery](./15-delivery-codec-api/) | Stable codec API |

## Rules

- Teaching codecs are **educational** — prefer vetted libs in production for DEFLATE.
- Security module enforces **expansion caps**; never create bombs.
- Wire labs cite **RFC 1950 / 1951 / 1952**.
