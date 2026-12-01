# dns-parser

## Goal

DNS header + QNAME + A/AAAA parse with caps

## Acceptance

- [ ] Tests with `cargo test`
- [ ] DNS 12-byte header parse/encode
- [ ] QNAME labels + compression pointer detect
- [ ] A/AAAA RDATA length gates
- [ ] QDCOUNT/ANCOUNT caps (fail-closed)
- [ ] Host-only goldens (no live network)

## Depends

Modules 02, 03, 13.
