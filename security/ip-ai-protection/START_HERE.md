# Start here

Goal: **hardcore mastery** of **Intellectual Property (IP) protection in the Age of AI** —
copyright / patent / trade secret / trademark vs AI outputs, training-data provenance,
SPDX license compatibility, origin-scan sketches, model-card IP fields, output copyright
gates, watermark *detect* fields (as data), prompt-cache tenant isolation, RAG corpus ACL,
trade-secret egress, employee AI-use policy, third-party ToS ingest *flags*, AI-assisted
commit attribution / SBOM link, DMCA takedown workflow sketch, model-weight export ACL,
eval leakage prevention, and delivery IP review gates — learn the hard way in Rust.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## Ethics (read first)

This track is **DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY**.

**Never:** piracy tools, DRM circumvention, model-steal / weight-exfiltration attack kits,
scraping toolkits, takedown-abuse automation, license-laundering recipes, or “how to ship
stolen content” playbooks.

**Always:** fail-closed publish and release gates, dataset license → train allow/deny,
SPDX conflict detect, synthetic origin-overlap sketches, model-card restrictions,
quote/known-phrase egress filters, watermark *detection fields* (not stripping),
tenant-isolated prompt caches, RAG ACL before retrieve, trade-secret pattern + destination
allowlist, approved-tool / shadow-AI deny, ToS *policy risk flags* (not scrape kits),
AI-commit attribution required, DMCA notice→preserve→remove *states*, weight export
clearance, eval contamination gates, IP checklist before ship.
Host-testable sketches — **no real court filings, DRM breakers, or live scrape farms**.

Companion: [`../iam-identity/`](../iam-identity/),
[`../../engineering/llm-ai/`](../../engineering/llm-ai/),
[`../secure-sdlc/`](../secure-sdlc/).

## Session 1

```bash
cd mastercoder/security/ip-ai-protection
make lab 00-01
# or: cargo test -p m00_ip_ai_mindset --lib
```

1. Skim `HARDCORE_PROGRAMMER.md` (ethics wall first)
2. Read `00-ip-ai-mindset/LESSON.md`
3. Study and re-type `00-01` / next lab
4. Mark `progress/TRACK.md` only when you can teach it

## Path

```
00–04   mindset → provenance → SPDX compat → origin scan → model-card IP
05–09   output copyright → watermark detect → prompt cache → RAG ACL → TS egress
10–14   employee AI policy → ToS ingest flags → SBOM attribution → DMCA SM → weight ACL
15–16   eval leakage → delivery IP review
projects/  proof
```

## Next action

Open `00-ip-ai-mindset/src/lab_00_01_ip_kinds_vs_ai.rs`, run `make lab 00-01`, blank and rebuild.
