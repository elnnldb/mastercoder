# Progress tracker

Mark `[x]` when green **and** you can explain without looking.

## 00 — health monitoring mindset
- [ ] 00-01 Health vs metrics vs logs
- [ ] 00-02 Golden signals

## 01 — liveness probe contract
- [ ] 01-01 Liveness fail → restart action
- [ ] 01-02 Failure threshold gate

## 02 — readiness probe contract
- [ ] 02-01 Readiness fail → remove from LB
- [ ] 02-02 Success threshold gate

## 03 — startup probe window
- [ ] 03-01 Slow start grace window
- [ ] 03-02 Startup then handoff to liveness

## 04 — dependency check graph
- [ ] 04-01 DB/cache/queue check nodes
- [ ] 04-02 Fail-any vs fail-critical

## 05 — health json payload
- [ ] 05-01 status + checks[] schema
- [ ] 05-02 No silent omit of failed check

## 06 — metrics counter / gauge / histogram
- [ ] 06-01 IR metric types
- [ ] 06-02 Label sets

## 07 — prometheus text exposition sketch
- [ ] 07-01 HELP/TYPE lines
- [ ] 07-02 Sample line encode

## 08 — sli definition
- [ ] 08-01 Availability ratio from counters
- [ ] 08-02 Latency success ratio

## 09 — slo objective window
- [ ] 09-01 Target + window
- [ ] 09-02 Compliance calc

## 10 — error budget burn
- [ ] 10-01 Burn rate
- [ ] 10-02 Burn → alert severity

## 11 — alert rule threshold
- [ ] 11-01 Expr threshold
- [ ] 11-02 For duration gate

## 12 — alert routing by severity
- [ ] 12-01 Severity enum
- [ ] 12-02 Pager vs ticket route

## 13 — heartbeat watchdog
- [ ] 13-01 Heartbeat record
- [ ] 13-02 Missed beat → down

## 14 — cardinality label cap
- [ ] 14-01 Label value allowlist/cap
- [ ] 14-02 Reject high-cardinality explosion

## 15 — scrape interval staleness
- [ ] 15-01 Scrape interval model
- [ ] 15-02 Stale metric detection

## 16 — delivery monitoring conformance
- [ ] 16-01 Probes + metrics checklist
- [ ] 16-02 SLO checklist gate

## Capstones
- [ ] probe-orchestrator
- [ ] health-json-api
- [ ] prom-text-encoder
- [ ] slo-budget-calc
- [ ] alert-router
- [ ] cardinality-guard
