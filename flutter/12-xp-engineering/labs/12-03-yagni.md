# Lab 12-03 — YAGNI

Written kata. Create `ANSWERS_12-03.md` beside this file.

## Prompts

1. You are tempted to add Riverpod + freezed + auto_route on a 2-screen internal tool. Argue YAGNI with a second-use rule.
2. Name one abstraction from modules 09–11 you would **not** introduce until a second feature needs it.
3. When does extracting a federated plugin (18) stop being YAGNI?
4. Tie your answer to a failure mode from module 15.

## Constraints

- Cite at least one XX-YY lab.
- No "it depends" without a decision.

## Answers

## 1. Riverpod + freezed + auto_route on a 2-screen tool

**Decision: do not add them.** Second-use rule: introduce a library when a *second* screen/feature would otherwise duplicate the same state/routing pattern. A 2-screen internal tool needs `setState` / a tiny controller (09-01) and `Navigator.push` (03-01). Riverpod/freezed/auto_route buy codegen tax, onboarding cost, and upgrade churn with no second consumer yet.

## 2. Abstraction to delay (09–11)

Delay a full **ports/adapters** graph (10-01) until a second data source appears (e.g. HTTP + cache). One in-memory map behind a function is enough for v1.

## 3. When federated plugins stop being YAGNI

When a **second platform** must ship with different native code (or a second team owns Android vs iOS). Until then a single-package MethodChannel (13-01) is fine. Federated layout (18-01) pays off at multi-platform ownership, not day one.

## 4. Tie to module 15

Premature architecture often ships **without** stale-async guards (15-01) or retry budgets (15-03). YAGNI on frameworks frees time to fix the production failure modes that actually page people.
