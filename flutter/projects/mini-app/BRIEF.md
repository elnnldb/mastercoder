# mini-app

## Goal

Cross-platform Flutter shell: adaptive navigation, two feature screens, deep link entry.

## Depends on

00–05, 03, 14

## Layout

```
projects/mini-app/
  lib/main.dart
  lib/shell/adaptive_scaffold.dart
  lib/features/...
  test/
  README.md
```

## Acceptance

- [ ] Breakpoints: bottom bar / rail (14-01)
- [ ] Imperative or declarative nav with back stack (03)
- [ ] Deep link opens detail screen (03-03) with validation hook
- [ ] dispose Controllers / subscriptions (05-03, 04-03)
- [ ] Mental checklist for web + mobile layouts

## Non-goals

Full auth, offline sync, plugin publishing.
