# Progress tracker

Mark `[x]` when green **and** you can explain without looking.

## 00 — logging mindset
- [ ] 00-01 Unstructured vs structured
- [ ] 00-02 Fail-closed schema

## 01 — log record core fields
- [ ] 01-01 Build core record
- [ ] 01-02 Required fields gate

## 02 — severity levels normalize
- [ ] 02-01 Trace→fatal map
- [ ] 02-02 Reject unknown level

## 03 — json line encode lossless
- [ ] 03-01 Encode ordered JSON
- [ ] 03-02 No silent drop

## 04 — ecs-like field set
- [ ] 04-01 Field catalog
- [ ] 04-02 Validate fields

## 05 — otel log attributes
- [ ] 05-01 Body and attributes
- [ ] 05-02 Dropped attrs count

## 06 — correlation trace/span ids
- [ ] 06-01 Bind trace/span
- [ ] 06-02 Request id bind

## 07 — context propagation baggage
- [ ] 07-01 Extract headers
- [ ] 07-02 Inject to logs

## 08 — pii redact before emit
- [ ] 08-01 Pattern redact
- [ ] 08-02 Never log secrets

## 09 — sampling and rate limit
- [ ] 09-01 Per-key sample
- [ ] 09-02 Overflow metric

## 10 — multi-sink routing
- [ ] 10-01 Route by level/service
- [ ] 10-02 Default sink required

## 11 — batch flush backpressure
- [ ] 11-01 Queue cap
- [ ] 11-02 Drop counter

## 12 — clock skew ts normalize
- [ ] 12-01 Mono vs wall
- [ ] 12-02 Reject future skew

## 13 — schema version compat
- [ ] 13-01 V1→v2 migrate
- [ ] 13-02 Unknown version reject

## 14 — audit vs app log split
- [ ] 14-01 Split channels
- [ ] 14-02 Tamper-evident append

## 15 — query filter field index
- [ ] 15-01 Presence index
- [ ] 15-02 Filter by field

## 16 — delivery log conformance gate
- [ ] 16-01 Required fields gate
- [ ] 16-02 Redact release gate

## Capstones
- [ ] json-line-logger
- [ ] ecs-validator
- [ ] correlation-propagator
- [ ] redact-pipeline
- [ ] multi-sink-router
- [ ] schema-migrator
