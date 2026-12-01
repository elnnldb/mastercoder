# Standards & references — Firewall + Proxy (defensive)

| Module | Standard / doc | Notes |
|--------|----------------|-------|
| `00-firewall-proxy-mindset` | **NIST SP 800-41 — firewall deployment mindset** | perimeter vs host vs app; fail-closed |
| `01-packet-5tuple-match` | **RFC 791 / RFC 8200 / RFC 793 — IP + TCP addressing** | src/dst IP/port/proto ACL match |
| `02-acl-ordered-rules` | **NIST SP 800-41 — ordered ACL / default deny** | first-match + default deny |
| `03-stateful-firewall-sketch` | **RFC 793 — TCP state; conntrack mental model** | NEW/ESTABLISHED/RELATED table |
| `04-nat-snat-dnat-sketch` | **RFC 1918 — private addressing + NAT rewrite sketch** | rewrite tables |
| `05-zone-based-policy` | **PCI DSS network segmentation concepts (high-level)** | trust/untrust/dmz matrix |
| `06-application-firewall-l7` | **RFC 7230 / RFC 9110 — HTTP semantics** | HTTP method/path allowlist |
| `07-forward-proxy-http` | **RFC 7230 / RFC 9110 — proxy request forms** | CONNECT + absolute-URI routing sketch |
| `08-reverse-proxy-upstream` | **RFC 7230 — Host / reverse-proxy routing** | host → upstream pool |
| `09-tls-terminate-policy` | **TLS terminate as policy data — no crypto impl** | SNI allowlist / cipher policy as data |
| `10-waf-rule-eval-sketch` | **Defensive WAF rule eval — NOT evasion** | signature id match on synthetic request fields |
| `11-hardware-appliance-capabilities` | **Vendor-neutral appliance capability concepts** | ASIC/offload/throughput catalog |
| `12-ha-failover-health` | **HA / failover ops practice** | active/standby health check gate |
| `13-logging-flow-records` | **Flow logging / SIEM normalize practice** | normalize deny/allow events |
| `14-policy-as-code-compile` | **Policy-as-code / change IR practice** | YAML-like IR → rule table |
| `15-delivery-change-control` | **Change control / rollback ops practice** | change window + rollback gate |

Primary anchors:

- **RFC 791** (IPv4), **RFC 8200** (IPv6) — addressing / packet meta
- **RFC 793** (TCP) — connection-oriented state mental model
- **RFC 1918** — private address space (NAT sketches)
- **RFC 7230 / RFC 9110** (HTTP) — methods, absolute-form, Host, proxies
- **NIST SP 800-41** — Guidelines on Firewalls and Firewall Policy
- **PCI DSS** — network segmentation concepts (high-level)
- Vendor-neutral **appliance / ASIC offload** capability concepts

Ethics: authorized lab / defensive config only — no bypass.
