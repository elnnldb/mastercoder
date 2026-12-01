# 08 — gRPC / protobuf RPC sketch

gRPC messages ride HTTP/2 DATA as length-prefaced blobs; misreading the compressed flag or protobuf wire type leaves RPCs hanging or skips unknown fields incorrectly. Prod stubs fail closed on oversize message lengths.

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

## Mental model

gRPC message: `compressed(1) + length(4 BE) + message`. Inside protobuf, each field starts with a tag = `(field_number << 3) | wire_type`; wire type 2 means length-delimited (string/bytes/embedded).

## Diagram

```text
  Client stub                         Server
    │                                    │
    │  HTTP/2 DATA: gRPC messages        │
    │───────────────────────────────────►│
    │  trailers: grpc-status             │
    │◄───────────────────────────────────│

  gRPC length-prefaced:
  | C(1) | Length(4 BE) | protobuf message… |
     └── 0=uncompressed, 1=compressed

  Protobuf field:
  | tag (varint) | value… |
     tag = (field_number << 3) | wire_type
     wire_type 2 → | len | bytes… |
```

## Labs

- `08-01` — Length-prefaced message (`lab_08_01_grpc_length_prefaced.c`)
- `08-02` — Tag / wire type sketch (`lab_08_02_protobuf_tag_wiretype.c`)

```bash
make lab ID=08-01
```

## Common Mistakes

Ignoring the compressed flag byte; treating length as little-endian; decoding wire type 2 without reading the inner length first.

## Checkpoint

1. What does the gRPC compressed flag mean for the following bytes?
2. Why is wire type 2 length-delimited, and how do you read it?
3. How is a protobuf tag packed from field number and wire type?
4. Why must message length be bounded before allocating the buffer?

## Standards

- **PRIMARY:** gRPC (industry) over HTTP/2 RFC 9113; Protocol Buffers Encoding (Google)
- See also track [REFERENCES.md](../REFERENCES.md)
