# 14-03 — YAGNI katas (written)

Write answers in `src/lab_14_03_yagni.rs` → `answers()` (see tests for required keys).
Each answer must be a real sentence (≥ 20 chars) that addresses the prompt.

## Scenarios

1. **over_abstract** — A teammate wants a generic `Repository<T, Id, Err, Ctx>` before you have a second store. What do you do and why?
2. **second_use** — You copied the same 8-line retry helper into a third module. When do you extract a shared crate/module?
3. **extract_trait** — Someone proposes `trait AlmostEverything` with 12 methods “for flexibility.” What smell is this and what’s the Rust fix?
4. **async_runtime** — Product asks for a custom async runtime “like tokio but ours.” Argue YAGNI vs when you’d actually build `mini-runtime`.
5. **unsafe_for_speed** — A PR adds `unsafe` to shave ~2% off a cold path with no benchmark. What’s your review comment?
