# Lab 19-01 — Web renderers (HTML / Canvaskit / Wasm)

Written kata. Create `ANSWERS_19-01.md` beside this file.

## Prompts

1. Compare HTML, Canvaskit, and WasmGC for: download size, text/SEO, pixel fidelity, perf.
2. Pick a renderer for (a) marketing landing, (b) internal dense dashboard, (c) drawing app — justify.
3. How do you CI-test more than one renderer without lying?
4. Relate to adaptive module `14-01` — does renderer choice change layout strategy?

## Constraints

- No single "always Canvaskit" answer.

## Answers

## 1. Compare

| | HTML | Canvaskit | WasmGC |
|--|------|-----------|--------|
| Download | Smallest | Large (Skia wasm) | Improving; still heavier than HTML |
| Text/SEO | Real DOM text — best SEO/accessibility | Drawn glyphs — weaker SEO | Similar to Canvaskit |
| Pixel fidelity | CSS/layout drift vs mobile | Closest to mobile Skia | High fidelity |
| Perf | Good for content sites | Strong for complex UI/animation | Competitive; toolchain maturing |

## 2. Picks

- **(a) Marketing landing:** HTML — SEO, fast first paint, real links.
- **(b) Internal dense dashboard:** Canvaskit (or Wasm when stable) — pixel parity with desktop/mobile Flutter, complex widgets.
- **(c) Drawing app:** Canvaskit/Wasm — custom paint fidelity matters more than SEO.

## 3. CI without lying

Build/test at least two renderers in CI (`--web-renderer html` and canvaskit/wasm as supported), smoke-test critical routes in both, and record bundle size per renderer. Do not claim “web green” from a single renderer job.

## 4. Relation to 14-01

Renderer choice does **not** replace breakpoint strategy. LayoutBuilder still picks bottomBar/rail/drawer from width (14-01). HTML may make text selection/SEO easier; Canvaskit keeps visual parity — adaptive chrome remains a layout concern, not a renderer toggle.
