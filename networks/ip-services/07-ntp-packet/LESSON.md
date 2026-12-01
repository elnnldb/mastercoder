# 07 — NTP packet

Host-testable IP services sketches (golden bytes; no live network). Defensive parse only.

## Mental model

NTP packet.

## Diagram

```text
  Client                              Service
  │                                   │
  │  query / request
  │──────────────────────────►│
  │                                   │
  │  reply / response
  │◄──────────────────────────│
  │                                   │
```

## Labs

- `07-01` — LI / VN / mode (`lab_07_01_li_vn_mode`)
- `07-02` — NTP timestamps (`lab_07_02_timestamps`)

```bash
make lab 07-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep wire formats real (not string catalogs)?
3. Do oversize counts/lengths fail closed?

## Standards

- **PRIMARY:** **RFC 5905** NTPv4 — LI/VN/mode + timestamps
- See also track [REFERENCES.md](../REFERENCES.md)
