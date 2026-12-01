> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production stacks.

# 18 — WireGuard vs IPsec SA sketch

VPN hardcore work compares **SA/peer identity models**, not DIY crypto. WireGuard uses a small peer key + allowed IPs table; IPsec uses SPI + traffic selectors + proposal suites.

## Mental model

**WG peer:** public key identity + allowed CIDRs. **IPsec SA:** SPI indexes keys; selectors match packets into the SA.

## Diagram

```text
  WireGuard                     IPsec
  ┌──────────────┐              ┌────────────────┐
  │ peer pubkey  │              │ SPI + proto    │
  │ endpoint UDP │              │ selectors      │
  │ allowed IPs  │              │ proposal suite │
  └──────────────┘              └────────────────┘
         │                              │
         └──── encrypt matched pkts ────┘
```

## Labs

- `18-01` — WG allowed-IP match
- `18-02` — IPsec selector match by SPI sketch

```bash
make lab ID=18-01
```

## Common Mistakes

DIY ChaCha; overlapping allowed IPs without policy; ignoring SPI uniqueness; conflating IKEv2 with ESP data path.

## Checkpoint

1. What identifies a WG peer?
2. What is an SPI for?
3. Why keep crypto in libraries/kernel?
4. How do allowed IPs act as a policy route?

## Standards

- **PRIMARY:** WireGuard whitepaper; IETF IPsec RFCs (4301/4303); IKEv2 RFC 7296
- See also track [REFERENCES.md](../REFERENCES.md)
