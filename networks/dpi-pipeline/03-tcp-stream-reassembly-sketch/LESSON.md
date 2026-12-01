# 03 — seq gaps → need-more; never invent payload

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production DPI appliances, libpcap live capture, or TLS stacks unless a lab explicitly says otherwise.

**AUTHORIZED LAB / NETWORK DEFENSE ONLY — no unauthorized sniffing, no TLS MITM attack kits, no malware C2 weaponization.**

## Mental model

TCP stream reassembly sketch: contiguous seq only; gaps need-more.

## Diagram

```text
  next_seq ──► segment.seq
       │ equal ──► append payload; next_seq += len
       │ >
       ▼
    NeedMore (do NOT invent bytes for the hole)
```

## Labs

- `03-01` — Contiguous seq → append payload (`lab_03_01_seq_contiguous`)
- `03-02` — Seq gap → NeedMore; no invent (`lab_03_02_gap_need_more`)

```bash
make lab 03-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized network defense / lab only)?

## Standards

- **PRIMARY:** RFC 793 — TCP sequence numbers / stream reassembly mental model
- See also track [REFERENCES.md](../REFERENCES.md)
