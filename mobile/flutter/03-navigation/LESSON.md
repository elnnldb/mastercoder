# 03 — Navigation & routing

Wrong Navigator context and open deep links are production incident classes.

## Mental model

```
Imperative push/pop
Named routes / onGenerateRoute
Deep link = Uri + allowlist
```

## Diagram

```text
  Navigator / Router
       │ push / pop / deep link
       ▼
  stack: [A, B, C]  ← top visible
```

## Do This

Study 03-01…03-03. Push/pop hello; 404 unknown; reject evil hosts.

```bash
./scripts/run-lab.sh 03-01
```

## What You Should See

Home↔detail; Settings named route; invalid deep link text.

## Explanation

MaterialPageRoute for imperative. onGenerateRoute centralizes URLs. Host allowlists before navigate.

## Common Mistakes

Using root context wrong; silent fallback for unknown routes; trusting any host.

## Extra Credit / Hard Mode

Add query-param validation; HARD MODE wipe parseDeepLink.

After green: delete function/widget bodies (keep signatures + tests), wait 48h, re-implement **blind** until green again. That is the hard way.

## Checkpoint

1. When prefer imperative vs named?
2. What must unknown routes show?
3. Why allowlist hosts?

## Standards

**PRIMARY:** Flutter framework docs + [Flutter style guide](https://github.com/flutter/flutter/wiki/Style-Guide-for-Flutter-Repo); language floor = Dart spec.
Track catalog: [REFERENCES.md](../REFERENCES.md).
