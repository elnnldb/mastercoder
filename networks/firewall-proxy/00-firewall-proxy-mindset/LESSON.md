# 00 — perimeter vs host vs app; fail-closed

**DEFENSIVE / AUTHORIZED LAB ONLY — host-testable rule engines and proxy pipeline sketches. No exploit/bypass PoCs; no live nftables/iptables mutation.**

## Mental model

perimeter vs host vs app; fail-closed.

## Diagram

```text
  untrusted net ──► perimeter filter ──► host filter ──► app allowlist
                         │ fail-closed default deny
```

## Labs

- `00-01` — Perimeter vs host vs app firewall roles (`lab_00_01_perimeter_vs_host`)
- `00-02` — Fail-closed default-deny gate (`lab_00_02_fail_closed`)

```bash
make lab 00-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized / defensive config only)?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** NIST SP 800-41 — firewall deployment mindset
- See also track [REFERENCES.md](../REFERENCES.md)
