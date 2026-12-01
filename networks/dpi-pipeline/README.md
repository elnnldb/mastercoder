# DPI Pipeline — hardcore **authorized Deep Packet Inspection**

Become expert at an **authorized DPI pipeline** in Rust: written authorization
and fail-closed scope gates, lossless capture-ring sketches with **explicit**
drop counters, exact Ethernet/IPv4 header spans, TCP reassembly without inventing
payload, HTTP parse-then-rewrite, L7 classify, defensive IDS-like rule match,
Host rewrite + IPv4/TCP checksum repair, TLS **record** boundaries, decrypt only
with **authorized lab keys** under policy allowlists, AEAD egress seal/verify,
zero-copy slice stages, backpressure metrics, PDU caps (reject not truncate),
and delivery goldens — all host-runnable (`cargo test --workspace --lib`).

## Ethics

**AUTHORIZED LAB / NETWORK DEFENSE ONLY.** This track never includes unauthorized sniffing/wiretap
recipes, TLS MITM attack kits / cert forge for interception abuse, or malware
C2 parsers as weaponization guides.

Content is **host-testable synthetic frames**, policy gates, and teaching crypto
fixtures. Decrypt only with keys marked for authorized lab use. Apply capture
or terminate only where you have written authorization.

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)

Companion: [`../networking/`](../networking/), [`../firewall-proxy/`](../firewall-proxy/),
[`../api-gateway/`](../api-gateway/), [`../../security/crypto/`](../../security/crypto/),
[`../ip-services/`](../ip-services/).

```bash
cd mastercoder/networks/dpi-pipeline
make lab 00-01
cargo test --workspace --lib
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [Ethics / auth](./00-dpi-ethics-authorization/) | Written auth + scope; fail-closed |
| 01 | [Capture ring](./01-capture-ring-lossless-sketch/) | Slot buffer; explicit drop counter |
| 02 | [Frame parse](./02-frame-parse-ethernet-ip/) | Ethernet/IPv4 spans; reject truncated |
| 03 | [TCP reassembly](./03-tcp-stream-reassembly-sketch/) | Seq gaps → need-more; no invent |
| 04 | [HTTP parse](./04-http-request-line-headers/) | Request-line/headers without mutate |
| 05 | [L7 classify](./05-l7-protocol-classify/) | Port + sig → Proto enum |
| 06 | [Rule match](./06-dpi-rule-match/) | Defensive pattern/id on slices |
| 07 | [Host rewrite](./07-rewrite-http-host-header/) | Edit copy; preserve other fields |
| 08 | [Checksum repair](./08-checksum-repair-ipv4-tcp/) | IPv4 + TCP after rewrite |
| 09 | [TLS record](./09-tls-record-boundary-parse/) | Header only; no plaintext w/o key |
| 10 | [Lab decrypt](./10-authorized-tls-decrypt-fixture/) | AUTHORIZED LAB KEY ONLY |
| 11 | [AEAD egress](./11-egress-encrypt-aead-sketch/) | Seal with key id; tag verify |
| 12 | [Decrypt policy](./12-policy-decrypt-allowlist/) | SNI/dest → decrypt permitted? |
| 13 | [Zero-copy](./13-zero-copy-slice-pipeline/) | Pipeline stage borrows input |
| 14 | [Drop metrics](./14-backpressure-drop-metrics/) | Explicit drop-reason counters |
| 15 | [PDU caps](./15-partial-frame-caps/) | Max PDU; reject not truncate |
| 16 | [Delivery](./16-delivery-dpi-conformance/) | Goldens + lossless accept gate |

## Rules

- Written authorization + scoped targets only; fail closed.
- Never silently drop accepted frames — counters must name the reason.
- Reject truncated / oversize; do not invent TCP payload for gaps.
- TLS decrypt only with authorized lab keys under policy allowlist.
- No unauthorized sniffing, MITM kits, or C2 weaponization content.
