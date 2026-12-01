# 06 — NAT / firewall ACL sketch

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

A single mis-ordered ACL line or exhausted NAT port map takes whole apps offline — first-match deny before allow is a classic prod footgun; SNAT failures look like “random” outbound timeouts.

## Mental model

- ACLs: ordered rules; **first match wins** (unless a product documents otherwise).
- SNAT/NAPT: rewrite source IP:port → public mapping; track reverse for replies.
- Sketches model policy tables, not iptables/nftables syntax.

## Diagram

```text
  Packet ──► ACL scan (top → bottom)
               │
               ├─ match DENY  → drop
               ├─ match ALLOW → continue
               └─ no match    → default (often deny)

  SNAT / NAPT:
  inside 10.0.0.5:40000  ──map──► 203.0.113.9:51000
  reply to :51000        ──unmap─► 10.0.0.5:40000
```

## Labs

- `lab_06_01_acl_match.c` — first-match ACL evaluation
- `lab_06_02_nat_port_map.c` — allocate / lookup SNAT port mapping

```bash
make lab ID=06-01
```

## Explanation

- Put specific denies/allows before broad catches; defaults matter.
- Port maps must be unique per public tuple or sessions collide.
- Return traffic only works if the reverse mapping still exists.

## Common Mistakes

- Last-match mental model on a first-match engine.
- Forgetting SNAT rewrites the *source*, not the destination.
- Leaking mappings forever → table exhaustion.

## Checkpoint

1. First-match vs last-match — which do these labs model?
2. What fields does SNAT/NAPT typically rewrite?
3. Why do replies need a reverse mapping?
4. What fails when the NAT port pool is exhausted?
5. Why is rule order a production incident class of its own?

## Standards

- **PRIMARY:** RFC 3022 (NAPT); RFC 2663 (NAT terminology)
- See also track [REFERENCES.md](../REFERENCES.md)
