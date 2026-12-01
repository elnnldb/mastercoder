# rtp-jitter-lab

## Goal

RTP header fields + jitter reorder/late-drop + NACK gaps

## Run

```bash
cd projects/rtp-jitter-lab
cargo test
```

**DEFENSIVE / INTEROP ONLY — host-testable WebRTC protocol sketches. No crypto forge, call interception abuse, or unauthorized media capture.**

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Host-testable sketches / fixtures only
- [ ] Ethics boundary respected

## Depends

Modules 05, 07, 08.
