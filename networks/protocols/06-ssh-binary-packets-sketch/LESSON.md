# 06 — SSH binary packets sketch

SSH readers that treat `packet_length` as “whole message including MAC” desync the stream and drop sessions under load. Account for MAC bytes after the packet; this module only sizes buffers — it does not verify crypto.

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

## Mental model

On the wire: `uint32 packet_length` covers `padding_length + payload + padding` only. MAC (if any) follows and is **not** inside `packet_length`. Total read = `4 + packet_length + mac_len`.

## Diagram

```text
  Client                              Server
    │                                    │
    │  binary packet || MAC              │
    │───────────────────────────────────►│
    │                                    │

  Layout:
  | packet_length(4) | pad_len(1) | payload | random padding | MAC |
         │                                              ▲
         └── covers pad_len+payload+padding ────────────┘
             (MAC is outside packet_length)

  payload_len = packet_length - 1 - padding_length
  total_read  = 4 + packet_length + mac_len
```

## Labs

- `06-01` — Packet length framing (`lab_06_01_ssh_packet_length.c`)
- `06-02` — MAC length accounting (`lab_06_02_ssh_mac_length_concept.c`)

```bash
make lab ID=06-01
```

## Common Mistakes

Including MAC inside `packet_length`; reading only `4+packet_length` when `mac_len>0`; “verifying” MAC in a teaching sketch that only sizes buffers.

## Checkpoint

1. What does `packet_length` cover, and what does it exclude?
2. How do you compute payload length from `packet_length` and `padding_length`?
3. Why teach MAC length without verifying or forging crypto?
4. What is `total_read` given `packet_length` and `mac_len`?

## Standards

- **PRIMARY:** RFC 4253 (SSH transport binary packets)
- See also track [REFERENCES.md](../REFERENCES.md)
