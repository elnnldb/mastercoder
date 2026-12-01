# 08 — Power / latency tradeoffs

Conn intervals and batching trade joules for lag.

## Diagram

```text
  register < L1 < L2 < L3 < DRAM < SSD < net
     ~1ns    ~ns   ~10ns ~40ns  ~100ns  ~µs   ~ms
```

## Labs

- `08-01` — Interval budget
- `08-02` — Batch latency

```bash
make lab ID=08-01
```

## Checkpoint

1. Events/minute formula?
2. When is batch=1 forced?

## Standards

- **PRIMARY:** Industry practice; BLE/Wi-Fi power-save parameters in SIG/IEEE docs
- See also track [REFERENCES.md](../REFERENCES.md)
