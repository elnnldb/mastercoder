# Lab 12-03 — YAGNI judgment (answers)

1. **Wait.** A full Exporter plugin system is speculative design for “maybe CSV and PDF.” Ship a simple JSON export function; introduce a thin factory only when a second format actually lands (XP simplicity + YAGNI).

2. **Wait.** Two similar screens do not yet prove a stable abstraction — a premature `DataTablePage` will bake in the wrong shared shape. Duplicate until the third use clarifies the real variation points (avoid speculative DRY).

3. **Wait** on a monorepo-wide Result monad library. A local `{ ok, data, message }` helper is enough until duplication across packages actually hurts; then extract module-02-style helpers, not a framework (ISP / YAGNI).

4. **Wait.** Virtualizing 50 items adds complexity and failure modes with no measured need. Optimize when profiles or real list sizes demand it (simplicity first).

5. **Build** a branded `ScanId` while already in that module — a type alias/brand is cheap, documents intent, and prevents stringly-typed mixups without designing a larger ID system (cheap correctness now).
