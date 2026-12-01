# 07 — Serialization (protobuf-like)

gRPC and many RPC stacks speak length-prefixed protobuf. A varint decoder that never stops on the continuation bit hangs the worker; a length-delimited field that trusts `len` without remaining-byte checks OOMs or truncates silently — both show up as “stuck requests” under load.

## Mental model

Keys pack `field_number << 3 | wire_type`. Wire type 0 = varint; type 2 = length-delimited blob. Continuations use the high bit of each byte.

## Diagram

```text
  Varint (unsigned): low 7 bits of data, MSB=1 means "more"
    300 = 0b1_0010_1100
    → bytes: 0xAC 0x02
       10101100  00000010
       ^cont     ^final

  Key = (field_number << 3) | wire_type
    field 1, wire type 2 (len-delim) → (1<<3)|2 = 0x0A

  Len-delim frame:
  | key | varint len | payload[len] |
           must have len bytes left
```

## Labs

- `07-01` — Encode/decode varints (`lab_07_01_varint.c`)
- `07-02` — Length-delimited field frame (`lab_07_02_len_delim_frame.c`)

```bash
make lab ID=07-01
```

Cap varint byte count; reject `len` that overruns the buffer. This is protobuf-*like* encoding practice, not a full schema codec.

## Common mistakes

Forgetting to clear the continuation bit when accumulating; allowing unbounded varint length; parsing payload before checking `remaining >= len`; mixing zigzag signed encoding into unsigned labs.

## Checkpoint

1. How do you encode `300` as an unsigned varint (bytes)?
2. What key byte is field 1 with wire type 2?
3. When must a varint decoder return an error instead of looping?
4. Why is wire type encoded in the low 3 bits of the key?
5. What fails first if `len` claims more bytes than remain after the key?

## Standards

- **PRIMARY:** Protocol Buffers Encoding (Google spec; not an RFC)
- See also track [REFERENCES.md](../REFERENCES.md)
