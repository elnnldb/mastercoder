> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production stacks.

# 16 — QUIC / HTTP/3 sketch

QUIC (RFC 9000) multiplexes reliable streams over UDP with TLS 1.3 integrated. HTTP/3 maps requests onto bidirectional streams. Hardcore work owns packet-number space, stream-ID type bits, and CRYPTO frame placement — without reimplementing a stack.

## Mental model

**Packet number** is not TCP seq. **Stream ID** low bits encode client/server and bidi/uni. **CRYPTO** frames carry the TLS handshake in-band.

## Diagram

```text
  UDP datagram
    └─ QUIC packet (header + PN)
         ├─ CRYPTO frame  → TLS 1.3 handshake
         ├─ STREAM frames → HTTP/3 request/response
         └─ ACK frames

  stream_id bits:
    bit0: initiator (0 client / 1 server)
    bit1: dir (0 bidi / 1 uni)
```

## Labs

- `16-01` — Stream ID type decode
- `16-02` — CRYPTO frame tag parse sketch

```bash
make lab ID=16-01
```

## Common Mistakes

Treating QUIC PN like TCP seq; ignoring stream-ID type bits; assuming HTTP/2 framing on QUIC.

## Checkpoint

1. What transport carries QUIC?
2. How do stream-ID bits encode initiator/direction?
3. Where does TLS live relative to TCP vs QUIC?
4. Why is this a sketch not a stack?

## Standards

- **PRIMARY:** RFC 9000 (QUIC), RFC 9114 (HTTP/3)
- See also track [REFERENCES.md](../REFERENCES.md)
