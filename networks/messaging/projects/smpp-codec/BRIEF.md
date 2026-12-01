# smpp-codec

## Goal

Encode/decode SMPP PDU header + submit_sm sketch

## Acceptance

- [ ] Tests with `cargo test`
- [ ] PDU header command_length/id/status/seq
- [ ] submit_sm destination + short_message round-trip sketch
- [ ] Host-only (no live SMSC)

## Depends

Modules 01, 03.
