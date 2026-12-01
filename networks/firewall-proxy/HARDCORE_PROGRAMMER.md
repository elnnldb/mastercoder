# Hardcore programmer alignment — Firewall + Proxy

Not “learn to bypass firewalls.” **Own defensive perimeter and proxy control planes** —
placement mindset, ACL engines, stateful models, NAT sketches, zone matrices,
L7 allowlists, forward/reverse proxy routing, TLS policy data, WAF signature eval,
appliance catalogs, HA gates, flow logs, policy-as-code, change control.

## Ethics wall

| Allowed | Forbidden |
|---------|-----------|
| 5-tuple / ACL first-match engines | Exploit / bypass PoCs |
| Stateful NEW/ESTABLISHED/RELATED sketches | Live nftables/iptables mutation recipes |
| SNAT/DNAT rewrite *tables* as data | Unauthorized perimeter changes |
| Zone matrices; L7 method/path allowlists | WAF evasion cookbooks |
| Forward/reverse proxy routing sketches | Real proxy abuse how-tos |
| TLS SNI/cipher **policy data** (no crypto impl) | Crypto break / downgrade attacks |
| WAF signature match on synthetic fields | Signature evasion tutorials |
| Appliance capability catalogs; HA gates | Vendor-specific exploit notes |
| Flow-log normalize; policy IR compile | Hiding deny events / audit bypass |

## How the pieces fit

```
00 Mindset ──► 01 5-tuple ──► 02 ACL order ──► 03 Stateful ──► 04 NAT ──► 05 Zones
        │
        └──── 06 L7 ──► 07 Forward proxy ──► 08 Reverse proxy ──► 09 TLS policy ──► 10 WAF
                              │
         11 Appliance ──► 12 HA ──► 13 Flow logs ──► 14 Policy-as-code ──► 15 Change control
```

| Concern | Modules | Expert bar |
|---------|---------|------------|
| Placement / fail-closed | 00, 02 | Teach default deny |
| Packet ACL | 01–03 | 5-tuple + first-match + state table |
| Rewrite / zones | 04–05 | SNAT/DNAT + matrix lookup |
| Proxy / L7 | 06–10 | Method/path + CONNECT + upstream + SNI + sig |
| Ops / delivery | 11–15 | Caps → HA → logs → compile → rollback |

## Tooling

| Command | Purpose |
|---------|---------|
| `make lab 00-01` | Test one lab filter |
| `./scripts/run-lab.sh 00-01` | Same |
| `make test` / `cargo test --workspace --lib` | All modules |
| `make progress` | TRACK reminder |

## Capstones

See [`projects/README.md`](./projects/README.md).
