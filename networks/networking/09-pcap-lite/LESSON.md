# 09 — PCAP lite

Broken capture files waste incident hours — wrong magic/endian or a mangled per-packet header and Wireshark refuses the dump while the outage window closes.

## Mental model

- Global header first (magic, version, snaplen, linktype), then repeating packet records.
- Classic magic `0xa1b2c3d4` (native) / `0xd4c3b2a1` (swapped) signals endianness.
- Each record: ts_sec, ts_usec, incl_len, orig_len, then `incl_len` bytes of packet.

## Diagram

```text
  File:
  [ Global Header (24 B) ]
  [ Rec hdr | packet bytes ]
  [ Rec hdr | packet bytes ]
  …

  Global: magic | vmaj | vmin | … | snaplen | network(linktype)
           ▲ 0xa1b2c3d4 (classic)

  Record header (16 B):
  | ts_sec | ts_usec | incl_len | orig_len |
```

## Labs

- `lab_09_01_pcap_write_header.c` — write classic global header fields
- `lab_09_02_pcap_parse_record.c` — parse record header + bounds

```bash
make lab ID=09-01
```

## Do This

Emit the magic and linktype correctly. Parse a record and refuse `incl_len` past the remaining file buffer.

## Common Mistakes

- Mixing pcap and pcapng layouts.
- Ignoring endian swap when magic is reversed.
- Trusting `orig_len` for how many bytes are actually stored (`incl_len`).

## Checkpoint

1. Classic pcap magic value(s)?
2. Which four fields sit in a classic record header?
3. Difference between `incl_len` and `orig_len`?
4. Why does magic encode endianness?
5. What should a parser do if `incl_len` exceeds remaining bytes?

## Standards

- **PRIMARY:** pcap/pcapng file format (industry; tcpdump/Wireshark)
- See also track [REFERENCES.md](../REFERENCES.md)
