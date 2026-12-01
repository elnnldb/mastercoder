# pcap-tuple-extract

## Goal

Extract Ethernet/IP/TCP 5-tuples from synthetic frame fixtures (not live capture recipes).

## Ethics

Synthetic fixtures only. Authorized forensics / defense only — no live unauthorized acquisition.

## Layout

```
projects/pcap-tuple-extract/
  Cargo.toml
  src/
  tests/
  fixtures/   # labeled synthetic only
```

## Acceptance

- [ ] parses Ethertype 0x0800 + IPv4
- [ ] emits proto/src/dst/ports 5-tuple
- [ ] ethics notice in README
- [ ] tests pass on synthetic fixtures

## Depends

Module 12
