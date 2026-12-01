# 01 — slot ring; explicit drop counter — never silent loss

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production DPI appliances, libpcap live capture, or TLS stacks unless a lab explicitly says otherwise.

**AUTHORIZED LAB / NETWORK DEFENSE ONLY — no unauthorized sniffing, no TLS MITM attack kits, no malware C2 weaponization.**

## Mental model

Slot buffer; drop counter explicit — never silent loss of accepted frames.

## Diagram

```text
  frame ──► ring slots [0..N)
              │ full?
              ▼
         accept → slot++     OR     drop_count++ (never silent)
```

## Labs

- `01-01` — Fixed-slot capture ring (`lab_01_01_slot_ring_buffer`)
- `01-02` — Ring-full → explicit drop counter (`lab_01_02_explicit_drop_counter`)

```bash
make lab 01-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized network defense / lab only)?

## Standards

- **PRIMARY:** PCAP / libpcap capture model (industry) — lossless accept vs explicit drop
- See also track [REFERENCES.md](../REFERENCES.md)
