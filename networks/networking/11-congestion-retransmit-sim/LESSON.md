# 11 — Congestion / retransmit sim

Silent loss without retransmit or a cwnd that never backs off turns a blip into a congestion collapse — apps see “stuck” RPCs while the path is merely recovering badly.

## Mental model

- RTO expiry → retransmit outstanding data; back off the timer.
- AIMD: additive increase when ACKs advance; multiplicative decrease on loss.
- Labs simulate the *policy*, not a full TCP stack or real RTT estimator.

## Diagram

```text
  send ──► in flight ──► ACK? ──yes──► advance / maybe ↑cwnd
               │              no (timeout)
               └──────────────► retransmit; ↑RTO; ↓cwnd (AIMD)

  cwnd over time (sketch):
    /\/\     loss
   /    \___/
  ↑ add     × multiply (e.g. halve)
```

## Labs

- `lab_11_01_timeout_retransmit.c` — decide retransmit on timeout
- `lab_11_02_cwnd_aimd.c` — AIMD update of congestion window

```bash
make lab ID=11-01
```

## Do This

Fire retransmit only after budgeted timeout. On loss, shrink cwnd; on success epochs, grow additively within caps.

## Common Mistakes

- Retransmitting every tick without an RTO gate.
- Additive *decrease* or multiplicative *increase* (inverted AIMD).
- Ignoring that multiple losses need coordinated backoff, not hammering.

## Checkpoint

1. When should a segment be retransmitted?
2. What does AIMD do to cwnd on loss vs on sustained progress?
3. Why back off RTO after repeated timeouts?
4. What user-visible symptom appears if cwnd never recovers?
5. How is this sim different from full RFC 5681/6298 implementations?

## Standards

- **PRIMARY:** RFC 5681 (TCP congestion control); RFC 6298 (RTO)
- See also track [REFERENCES.md](../REFERENCES.md)
