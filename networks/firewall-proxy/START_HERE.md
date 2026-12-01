# Start here

Goal: **hardcore mastery** of **defensive firewall + proxy engineering** —
perimeter vs host vs app placement, fail-closed ACL evaluation, 5-tuple match,
ordered rules, stateful inspect models, NAT rewrite sketches, zone matrices,
L7 allowlists, forward/reverse proxy routing, TLS terminate as *policy data*,
defensive WAF rule eval, appliance capability catalogs, HA failover gates,
flow-log normalization, policy-as-code compile, and change-control/rollback —
learn the hard way in Rust.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## Ethics (read first)

This track is **AUTHORIZED LAB / DEFENSIVE CONFIG ONLY**.

**Never:** exploit/bypass PoCs, WAF evasion cookbooks, live nftables/iptables
mutation runbooks for unauthorized systems, or step-by-step compromise of
perimeter controls.

**Always:** host-testable rule engines; packet-meta and HTTP proxy pipeline
sketches; fail-closed defaults; synthetic fixtures; apply real device changes
only where you are authorized.

Companion tracks: [`../networking/`](../networking/), [`../protocols/`](../protocols/),
[`../wireless/`](../wireless/).

## Session 1

```bash
cd mastercoder/networks/firewall-proxy
make lab 00-01
# or: cargo test -p m00_firewall_proxy_mindset --lib
```

1. Skim `HARDCORE_PROGRAMMER.md`
2. Read `00-firewall-proxy-mindset/LESSON.md`
3. Study and re-type `00-01` / next lab
4. Mark `progress/TRACK.md` only when you can teach it

## Path

```
00–05   mindset → 5-tuple → ACL order → stateful → NAT → zones
06–10   L7 firewall → forward proxy → reverse proxy → TLS policy → WAF eval
11–15   appliance caps → HA → flow logs → policy-as-code → change control
projects/  proof
```

## Next action

Open `00-firewall-proxy-mindset/src/lab_00_01_perimeter_vs_host.rs`, run `make lab 00-01`, blank and rebuild.
