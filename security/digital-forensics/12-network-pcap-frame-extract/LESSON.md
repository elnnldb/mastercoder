# 12 — PCAP frame field extract

**AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.**

## Mental model

Study each lab header (**WHY** / **HARD MODE**). Predict before you run.

## Diagram

```text
  packet (5-tuple)
       │
       ▼
  ordered rules ── match? ──yes──► action (allow/deny/log)
       │ no
       ▼
  next rule … → default deny
```

## Labs

- `12-01` — Ethernet + IP parse (`lab_12_01_eth_ip_parse`)
- `12-02` — TCP 5-tuple extract (`lab_12_02_tcp_five_tuple`)

```bash
make lab 12-01
# or: cargo test -p m12_network_pcap_frame_extract --lib
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the authorized-forensics boundary (synthetic fixtures only)?

## Standards

- **PRIMARY:** PCAP / libpcap; Ethernet/IP/TCP field extract
- See also track [REFERENCES.md](../REFERENCES.md)
