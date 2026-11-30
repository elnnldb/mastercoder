# Lab 12-03 — YAGNI judgment (written)

No code. Write answers in `12-03-answers.md` (create it).

For each scenario, choose **build now** / **wait** and justify in ≤3 sentences using XP simplicity + SOLID.

1. You need JSON export. Product mentions “maybe CSV and PDF later.” Do you build a full Exporter plugin system today?
2. Two screens share similar fetch+table. Third screen might. Extract a shared `DataTablePage` abstraction now?
3. Electron IPC returns `{ ok, data, message }`. Do you introduce a monorepo-wide Result monad library before the third package needs it?
4. A list is 50 items. Do you add virtualization “for scale”?
5. Types allow `string` for scan IDs. Do you brand `ScanId` now while touching that module?

Self-check: experts usually **wait** on 1, 2, 4; **build** thin factories when a second format lands; **brand IDs** when in the module (cheap); **Result helpers** when duplication hurts (module 02 style, not a framework).
