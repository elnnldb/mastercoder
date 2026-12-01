# smtp-session-sim

## Goal

Simulate SMTP EHLO→MAIL→RCPT→DATA reply gate with size caps

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Session state machine for EHLO/MAIL/RCPT/DATA
- [ ] Reply code checks
- [ ] Message/line size caps fail-closed
- [ ] Host-only (no live MTA)

## Depends

Modules 01, 02.
