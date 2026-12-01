# Progress tracker

Mark `[x]` when green **and** you can explain without looking.

## 00 — gateway mindset
- [ ] 00-01 Edge vs mesh vs BFF
- [ ] 00-02 Fail-closed defaults

## 01 — route match path method
- [ ] 01-01 Path prefix/exact
- [ ] 01-02 Method match

## 02 — route priority conflicts
- [ ] 02-01 Specificity score
- [ ] 02-02 Conflict order

## 03 — upstream cluster lb
- [ ] 03-01 Round-robin
- [ ] 03-02 Weighted pick

## 04 — health checks outlier
- [ ] 04-01 Healthy set
- [ ] 04-02 Outlier eject

## 05 — authn jwt gate sketch
- [ ] 05-01 Bearer present
- [ ] 05-02 Exp claim parse

## 06 — authz scope rbac
- [ ] 06-01 Scope allow
- [ ] 06-02 Role RBAC

## 07 — rate limit token bucket
- [ ] 07-01 Token bucket
- [ ] 07-02 Per-key buckets

## 08 — request transform headers
- [ ] 08-01 Add/strip headers
- [ ] 08-02 Rename headers

## 09 — response filter status map
- [ ] 09-01 Status remap
- [ ] 09-02 Error envelope

## 10 — timeout retry budget
- [ ] 10-01 Deadline
- [ ] 10-02 Retry budget

## 11 — circuit breaker sketch
- [ ] 11-01 Closed/open
- [ ] 11-02 Half-open

## 12 — cors preflight policy
- [ ] 12-01 Allow origin
- [ ] 12-02 Preflight headers

## 13 — api versioning strip
- [ ] 13-01 Path version
- [ ] 13-02 Header version rewrite

## 14 — observability access log
- [ ] 14-01 Access event
- [ ] 14-02 Redact fields

## 15 — plugin chain order
- [ ] 15-01 Pipeline order
- [ ] 15-02 Order invariants

## 16 — config hot reload validate
- [ ] 16-01 Config validate
- [ ] 16-02 Atomic swap

## 17 — delivery canary traffic split
- [ ] 17-01 Weight split
- [ ] 17-02 Canary pick
