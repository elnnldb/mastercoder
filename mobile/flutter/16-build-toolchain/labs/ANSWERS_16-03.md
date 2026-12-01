# Answers — 16-03 Tree-shake + size

## 1. Common bloat

1. Full Material icon fonts when only a handful of icons are used.
2. Large raster assets (unwebp’d PNGs / unused 3x densities) shipped to web.
3. Extra font families / weights never referenced in `TextStyle`.

## 2. Deferred imports / tree-shaken icons

Tree-shaken `Icons.*` / deferred libraries shrink the main download by omitting unused glyphs and code. **What breaks:** dynamic icon names (`IconData` from strings), reflective access, and assuming every asset is in the main bundle (deferred routes 404 until loaded).

## 3. Size budgets

- **Mobile release IPA/APK:** ~30–40 MB download budget for a product app (stores punish larger).
- **Web main+worker:** ~2–5 MB compressed first load for internal tools; marketing sites tighter (~1 MB).

Web pays every visit over the network; mobile pays once per update — so web budgets are stricter even for the “same” app (tie to 16-02 targets).

## 4. Measure per target (16-02)

| Target | Measure |
|--------|---------|
| android/ios | `flutter build apk/ipa --analyze-size` / DevTools app size |
| web | Network panel transfer size + `flutter build web --analyze-size` |
| desktop | Artifact MB + cold-start RSS |

**Before/after plan:** record baseline size per CI matrix entry → enable tree-shaken icons / drop unused fonts → rebuild same targets → compare delta and fail CI if web main exceeds budget.
