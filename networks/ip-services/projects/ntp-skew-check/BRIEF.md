# ntp-skew-check

## Goal

NTP LI/VN/mode + transmit timestamp skew gate

## Acceptance

- [ ] Tests with `cargo test`
- [ ] LI/VN/mode bitfield
- [ ] 48-byte header transmit timestamp at offset 40
- [ ] skew_within helper
- [ ] Reject truncated headers
- [ ] No amplification recipes

## Depends

Module 07.
