# VA workflows index (authorized / synthetic)

Industry scanner workflow vocabulary — **not** product lock-in.

| Workflow | Modules | Fixture focus |
|----------|---------|---------------|
| Authorize scan | 00, 04 | RoE + scope + cred handle |
| Inventory → discover | 01, 02 | CMDB assets + probe lines |
| Policy → job | 03, 09 | Profile kinds + state machine |
| Catalog → finding → CVSS | 05, 06, 07 | Plugin metadata + normalize + vector |
| Triage SLA / FP | 08, 12 | Deadlines + accept-risk expiry |
| Repo / export | 10, 11 | Zone binding + UUID chunks |
| Remediate / comply / report | 13–15 | Ticket verify + control map + rollup |
| Continuous VA | 16 | Cadence + delta-new gate |

All inputs are **synthetic fixtures**. Findings remain **metadata only**.
