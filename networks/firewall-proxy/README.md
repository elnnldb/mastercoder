# Firewall + Proxy — hardcore **defensive perimeter / proxy engineering**

Become expert at **firewall and proxy control planes** in Rust: perimeter vs host
vs app mindset, fail-closed defaults, 5-tuple ACL match, ordered first-match
rules, stateful NEW/ESTABLISHED/RELATED sketches, SNAT/DNAT rewrite tables,
zone matrices (trust/untrust/DMZ), L7 method/path allowlists, forward-proxy
CONNECT + absolute-URI routing, reverse-proxy host→upstream pools, TLS terminate
**as policy data**, defensive WAF signature eval on synthetic fields, appliance
capability catalogs, HA health/failover gates, flow-log normalization,
policy-as-code compile, and change-window/rollback gates — all host-runnable
(`cargo test --workspace --lib`).

## Ethics

**AUTHORIZED LAB / DEFENSIVE CONFIG ONLY.** This track never includes exploit or
bypass PoCs, WAF evasion cookbooks, or live nftables/iptables mutation recipes.

Content is **rule engines, packet-meta, and HTTP proxy pipeline sketches** you
can unit-test on a host. Apply configs only in environments you are authorized
to change.

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)

Companion: [`../networking/`](../networking/), [`../protocols/`](../protocols/),
[`../wireless/`](../wireless/).

```bash
cd mastercoder/networks/firewall-proxy
make lab 00-01
cargo test --workspace --lib
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [Mindset](./00-firewall-proxy-mindset/) | Perimeter vs host vs app; fail-closed |
| 01 | [5-tuple match](./01-packet-5tuple-match/) | Src/dst IP/port/proto ACL match |
| 02 | [Ordered ACL](./02-acl-ordered-rules/) | First-match + default deny |
| 03 | [Stateful sketch](./03-stateful-firewall-sketch/) | NEW/ESTABLISHED/RELATED table |
| 04 | [NAT sketch](./04-nat-snat-dnat-sketch/) | SNAT/DNAT rewrite tables |
| 05 | [Zone policy](./05-zone-based-policy/) | Trust/untrust/DMZ matrix |
| 06 | [L7 firewall](./06-application-firewall-l7/) | HTTP method/path allowlist |
| 07 | [Forward proxy](./07-forward-proxy-http/) | CONNECT + absolute-URI routing |
| 08 | [Reverse proxy](./08-reverse-proxy-upstream/) | Host → upstream pool |
| 09 | [TLS policy](./09-tls-terminate-policy/) | SNI allowlist / cipher policy data |
| 10 | [WAF eval](./10-waf-rule-eval-sketch/) | Signature match on synthetic fields |
| 11 | [Appliance caps](./11-hardware-appliance-capabilities/) | ASIC/offload/throughput catalog |
| 12 | [HA failover](./12-ha-failover-health/) | Active/standby health gate |
| 13 | [Flow logs](./13-logging-flow-records/) | Normalize deny/allow events |
| 14 | [Policy-as-code](./14-policy-as-code-compile/) | YAML-like IR → rule table |
| 15 | [Change control](./15-delivery-change-control/) | Change window + rollback gate |

## Rules

- Authorized environments only; defensive configuration mindset.
- Fail closed: default deny; unmatched → deny.
- Sketches and synthetic fixtures only — no live firewall mutation required.
- No exploit, bypass, or WAF-evasion code.
