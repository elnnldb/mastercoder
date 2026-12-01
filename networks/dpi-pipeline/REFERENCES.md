# Standards & references — DPI Pipeline (authorized defense)

| Module | Standard / doc | Notes |
|--------|----------------|-------|
| `00-dpi-ethics-authorization` | **NIST SP 800-94 — IDS / authorized monitoring (high-level)** | written auth + scope; fail-closed |
| `01-capture-ring-lossless-sketch` | **PCAP / libpcap capture model (industry)** | slot ring; explicit drops |
| `02-frame-parse-ethernet-ip` | **RFC 791 + Ethernet II** | exact spans; reject truncated |
| `03-tcp-stream-reassembly-sketch` | **RFC 793 — TCP sequence / reassembly** | gaps → need-more; no invent |
| `04-http-request-line-headers` | **RFC 2616 / RFC 9110 — HTTP** | parse without mutate |
| `05-l7-protocol-classify` | **IANA ports + DPI sig classify concepts** | port + sig → Proto |
| `06-dpi-rule-match` | **NIST SP 800-94 + Suricata/Snort concepts** | pattern/id — NOT evade |
| `07-rewrite-http-host-header` | **RFC 9110 — Host** | rewrite on copy |
| `08-checksum-repair-ipv4-tcp` | **RFC 791 / RFC 793 checksums** | repair after rewrite |
| `09-tls-record-boundary-parse` | **RFC 8446 — TLS record layer** | header only |
| `10-authorized-tls-decrypt-fixture` | **RFC 8446 + authorized lab key** | AUTHORIZED LAB KEY ONLY |
| `11-egress-encrypt-aead-sketch` | **NIST AEAD (seal/open mental model)** | key id + tag verify |
| `12-policy-decrypt-allowlist` | **TLS terminate policy / allowlist** | SNI/dest → decrypt? |
| `13-zero-copy-slice-pipeline` | **Zero-copy pipeline practice** | borrow stages |
| `14-backpressure-drop-metrics` | **Observability / drop-reason practice** | explicit counters |
| `15-partial-frame-caps` | **Defensive PDU caps** | reject ≠ truncate |
| `16-delivery-dpi-conformance` | **Golden / conformance practice** | lossless accept gate |

Primary anchors:

- **RFC 791** (IPv4), **RFC 8200** (IPv6) — headers / lengths
- **RFC 793** (TCP) — sequence, checksum, stream model
- **RFC 2616 / RFC 9110** (HTTP) — request-line, headers, Host
- **RFC 8446** (TLS 1.3) — record framing; plaintext only with keys
- **PCAP / libpcap** — capture record model (industry)
- **Suricata / Snort** — IDS match *concepts* as industry (not evade)
- **NIST AEAD** — authenticated encryption seal/open
- **NIST SP 800-94** — Guide to Intrusion Detection (high-level)

Ethics: authorized lab / network defense only — no unauthorized interception, no MITM kits.
