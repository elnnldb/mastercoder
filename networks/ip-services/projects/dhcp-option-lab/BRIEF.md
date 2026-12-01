# dhcp-option-lab

## Goal

DHCPv4 options TLV encode/decode + msg-type

## Acceptance

- [ ] Tests with `cargo test`
- [ ] op/htype/xid prefix
- [ ] Magic cookie check
- [ ] Options TLV with END
- [ ] Message-type 53 DISCOVER/OFFER
- [ ] Option length caps; host-only

## Depends

Modules 05, 13.
