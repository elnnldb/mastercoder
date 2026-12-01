# Progress tracker

Mark `[x]` when green **and** you can explain without looking.

## 00 — Streaming mindset
- [ ] 00-01 Incremental byte consume
- [ ] 00-02 NeedMoreData signal

## 01 — Framing / length-prefix
- [ ] 01-01 u32 BE length-prefix frame
- [ ] 01-02 Split stream into frames

## 02 — JSON tokenizer
- [ ] 02-01 Scan JSON tokens
- [ ] 02-02 JSON string escape decode

## 03 — JSON DOM vs SAX
- [ ] 03-01 SAX-style event stream
- [ ] 03-02 DOM build from events

## 04 — Protobuf wire types
- [ ] 04-01 Decode field key / wire type
- [ ] 04-02 Skip unknown field

## 05 — Protobuf decode sketch
- [ ] 05-01 Decode protobuf varint
- [ ] 05-02 Decode length-delimited field

## 06 — ASN.1 BER TLV
- [ ] 06-01 Parse BER TLV
- [ ] 06-02 Nested SEQUENCE walk
- [ ] 06-03 Tag class decode
- [ ] 06-04 Indefinite length walk

## 07 — ASN.1 DER strict
- [ ] 07-01 Reject indefinite length
- [ ] 07-02 Enforce shortest DER length
- [ ] 07-03 INTEGER minimal form
- [ ] 07-04 SET OF sorted check

## 08 — CSV edge cases
- [ ] 08-01 Quoted CSV fields
- [ ] 08-02 Embedded delimiter / newline

## 09 — Schema evolution
- [ ] 09-01 Optional field forward compat
- [ ] 09-02 Default for missing field

## 10 — Zero-copy views
- [ ] 10-01 Zero-copy slice view
- [ ] 10-02 Split borrow without alloc

## 11 — Backpressure parsers
- [ ] 11-01 Parser buffer limit
- [ ] 11-02 Pause when full / resume

## 12 — Fuzz reject garbage
- [ ] 12-01 Reject invalid frames
- [ ] 12-02 No panic on garbage

## 13 — XP golden vectors
- [ ] 13-01 Golden varint vectors
- [ ] 13-02 Golden TLV vectors

## 14 — Production partial messages
- [ ] 14-01 Partial frame assembly
- [ ] 14-02 Sticky buffer across reads

## 15 — Security parser DoS defense
- [ ] 15-01 Max nesting depth
- [ ] 15-02 Max message size

## 16 — Schema registry sketch
- [ ] 16-01 Schema id lookup
- [ ] 16-02 Compat check on register

## 17 — ASN.1 encoding rules map
- [ ] 17-01 Rules catalog
- [ ] 17-02 Pick rule for use-case

## 18 — ASN.1 CER canonical
- [ ] 18-01 CER vs DER forms
- [ ] 18-02 CER string fragments

## 19 — ASN.1 OER / COER
- [ ] 19-01 OER fixed vs variable
- [ ] 19-02 COER canonical checks
- [ ] 19-03 OPTIONAL presence bitmap

## 20 — ASN.1 PER / UPER
- [ ] 20-01 OPTIONAL preamble bits
- [ ] 20-02 Constrained INTEGER bits

## Capstones
- [ ] length-prefix-codec
- [ ] json-event-printer
- [ ] protobuf-skip-unknown
- [ ] asn1-der-lint
- [ ] csv-record-reader
- [ ] schema-registry-lite
