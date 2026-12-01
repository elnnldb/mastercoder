# Standards & RFC references — Compression

| Module | Standard / RFC | Notes |
|--------|----------------|-------|
| `00-compression-mindset` | Industry practice; Shannon source coding background | Ratio/speed/CPU tradeoffs |
| `01-rle` | Industry practice (PackBits-like / TIFF RLE variants) | Teaching RLE, not a specific product codec |
| `02-huffman-tree` | Huffman 1952; DEFLATE uses Huffman in [RFC 1951](https://datatracker.ietf.org/doc/html/rfc1951) | Tree construction |
| `03-canonical-huffman` | [RFC 1951](https://datatracker.ietf.org/doc/html/rfc1951) §3.2.2 | Canonical code assignment |
| `04-lz77-window` | LZ77 (Ziv–Lempel 1977); DEFLATE LZ77 in RFC 1951 | Distance/length tokens |
| `05-lzss-sketch` | LZSS (Storer–Szymanski); industry variants | Flag bit + literal/backref |
| `06-deflate-blocks-mental` | **[RFC 1951](https://datatracker.ietf.org/doc/html/rfc1951)** (DEFLATE) | BFINAL/BTYPE block structure |
| `07-zlib-wrapper` | **[RFC 1950](https://datatracker.ietf.org/doc/html/rfc1950)** (ZLIB) | CMF/FLG/(DICTID)/Adler-32 |
| `08-gzip-members` | **[RFC 1952](https://datatracker.ietf.org/doc/html/rfc1952)** (GZIP) | ID1/ID2/CM/FLG/MTIME/…/CRC32/ISIZE |
| `09-dictionary-preset` | RFC 1950 FDICT / preset dictionaries | Dict identification |
| `10-integrity-crc` | [ISO 3309](https://www.iso.org/standard/5035.html) / Ethernet CRC-32; RFC 1952 CRC | Gzip trailer CRC |
| `11-streaming-inflate-sketch` | RFC 1951 streaming inflate industry practice | Chunked consumer |
| `12-format-sniff` | RFC 1950/1952 magic; raw DEFLATE has no magic | Sniff gzip vs zlib vs raw |
| `13-xp-golden-vectors` | Industry practice (golden vectors) | Characterization tests |
| `14-security-zip-bomb-awareness` | Industry defensive practice; OWASP file upload guidance | Size/ratio caps only |
| `15-delivery-codec-api` | SemVer; Rust API guidelines (industry) | Stable codec surface |

Primary wire formats for this track: **RFC 1950 (zlib), RFC 1951 (DEFLATE), RFC 1952 (gzip)**.
