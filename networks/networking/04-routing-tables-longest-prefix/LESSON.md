# 04 — Routing / LPM

Forwarding picks the most specific matching prefix (longest prefix match), not the first table row. Preferring a short default over a longer customer route blackholes traffic; LPM makes “most specific wins” the default mental model for CIDR tables.

## Mental model

- Match every covering prefix; win = max `plen`.
- Default route is `/0` — always matches, rarely should win.
- Keeping the table sorted by `plen` descending speeds linear LPM scans.

## Diagram

```text
  destination IP bits ──► walk trie / scan table

           *
          / \
         0   1
        /     \
      10      11...
      / \
   100  101...

  Example table:
    0.0.0.0/0      → gw A   (default, plen 0)
    10.0.0.0/8     → gw B
    10.1.2.0/24    → gw C   ◄── wins for 10.1.2.9 (longest)

  Lookup: match all covering prefixes; select max prefix length
```

## Labs

- `lab_04_01_lpm_match.c` — LPM over IPv4 CIDR routes
- `lab_04_02_route_insert_sort.c` — insert preserving plen-descending order

```bash
make lab ID=04-01
```

## Explanation

- Mask: `plen == 0 ? 0 : (~0u << (32 - plen))`.
- Compare `(addr & mask) == (net & mask)`; track best `plen`.
- Insert shifts shorter prefixes down so scans can stop early in optimized variants.

## Common Mistakes

- First-match instead of longest-match.
- Using host masks without applying them to both addr and net.
- Inserting out of order then assuming linear scan still LPM-correct without scanning all.

## Checkpoint

1. Why longest prefix instead of first row?
2. What is the default route’s prefix length?
3. Who wins for `10.1.2.9` given `/8`, `/16`, `/24`, `/0`?
4. Why sort routes by descending `plen`?
5. What happens if a more-specific route points to a dead next-hop?

## Standards

- **PRIMARY:** RFC 4632 (CIDR); LPM industry practice
- See also track [REFERENCES.md](../REFERENCES.md)
