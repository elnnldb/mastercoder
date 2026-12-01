# Start here

Goal: **hardcore mastery** of an **authorized Deep Packet Inspection (DPI)
pipeline** — fast lossless parse, inspect, rewrite, and crypto boundaries —
learn the hard way in Rust with host-testable synthetic frames.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## Ethics (read first)

This track is **AUTHORIZED LAB / NETWORK DEFENSE ONLY**.

**Never:** unauthorized sniffing/wiretap recipes against networks you do not
own; TLS MITM attack kits / certificate forge for interception abuse; malware
C2 parsers as weaponization guides.

**Always:** written authorization + scope gates (fail-closed); synthetic
fixtures; explicit drop counters; decrypt only with keys marked for authorized
lab use; encrypt egress correctly under policy.

Companion tracks: [`../networking/`](../networking/),
[`../firewall-proxy/`](../firewall-proxy/), [`../api-gateway/`](../api-gateway/),
[`../../security/crypto/`](../../security/crypto/),
[`../ip-services/`](../ip-services/).

## Session 1

```bash
cd mastercoder/networks/dpi-pipeline
make lab 00-01
# or: cargo test -p m00_dpi_ethics_authorization --lib
```

1. Skim `HARDCORE_PROGRAMMER.md`
2. Read `00-dpi-ethics-authorization/LESSON.md`
3. Study and re-type `00-01` / next lab
4. Mark `progress/TRACK.md` only when you can teach it

## Path

```
00–05   ethics → capture ring → frame parse → TCP reassembly → HTTP → L7 classify
06–11   rule match → Host rewrite → checksum → TLS record → lab decrypt → AEAD egress
12–16   decrypt policy → zero-copy → drop metrics → PDU caps → delivery goldens
projects/  proof
```

## Next action

Open `00-dpi-ethics-authorization/src/lab_00_01_written_authorization.rs`, run
`make lab 00-01`, blank and rebuild.
