# 15 — Security spoof detect

Spoofed packets with impossible TTLs or conflicting MAC↔IP claims slip past naive allow-lists — without local anomaly checks, attackers piggyback trust you thought you had on-link.

## Mental model

- TTL far from a learned baseline (beyond slack) → anomaly flag (heuristic, not proof).
- Bind table: same IP claiming a different MAC → conflict (−1).
- Complements ingress filtering (BCP 38); does not replace it.

## Diagram

```text
  expect TTL≈64, slack=4
  observed 60  → ok
  observed 255 → ANOMALY

  MAC↔IP bind:
  10.0.0.1 → 02:00:00:00:00:01   (learn)
  10.0.0.1 → 02:00:00:00:00:01   (ok)
  10.0.0.1 → 02:00:00:00:00:02   (CONFLICT)
```

## Labs

- `lab_15_01_ttl_anomaly.c` — flag TTL outside expect±slack
- `lab_15_02_mac_ip_bind.c` — detect conflicting ARP-like claims

```bash
make lab ID=15-01
```

## Do This

Tune slack carefully — too tight false-positives; too loose misses spoofs. On conflict, fail closed for the local binding decision.

## Common Mistakes

- Treating TTL anomaly as cryptographic authentication.
- Overwriting MAC bindings silently on conflict.
- Ignoring that legitimate path changes can move TTL (document baselines).

## Checkpoint

1. What TTL anomaly signal do the labs compute?
2. What does a MAC↔IP conflict mean operationally?
3. Why is BCP 38 / ingress filtering still required?
4. Return codes for insert vs match vs conflict in the bind lab?
5. Give one false-positive cause for TTL checks.

## Standards

- **PRIMARY:** BCP 38 / RFC 2827; RFC 3704 (ingress filtering)
- See also track [REFERENCES.md](../REFERENCES.md)
