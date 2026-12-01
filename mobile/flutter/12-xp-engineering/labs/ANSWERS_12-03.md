# Answers — 12-03 YAGNI

## 1. Riverpod + freezed + auto_route on a 2-screen tool

**Decision: do not add them.** Second-use rule: introduce a library when a *second* screen/feature would otherwise duplicate the same state/routing pattern. A 2-screen internal tool needs `setState` / a tiny controller (09-01) and `Navigator.push` (03-01). Riverpod/freezed/auto_route buy codegen tax, onboarding cost, and upgrade churn with no second consumer yet.

## 2. Abstraction to delay (09–11)

Delay a full **ports/adapters** graph (10-01) until a second data source appears (e.g. HTTP + cache). One in-memory map behind a function is enough for v1.

## 3. When federated plugins stop being YAGNI

When a **second platform** must ship with different native code (or a second team owns Android vs iOS). Until then a single-package MethodChannel (13-01) is fine. Federated layout (18-01) pays off at multi-platform ownership, not day one.

## 4. Tie to module 15

Premature architecture often ships **without** stale-async guards (15-01) or retry budgets (15-03). YAGNI on frameworks frees time to fix the production failure modes that actually page people.
