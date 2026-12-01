# 19 — Platform deep

Renderers, windowing, lifecycle — platform is not a theme toggle.

## Mental model

```
HTML vs Canvaskit vs Wasm
Dirty close confirm
Pause → checkpoint
```

## Diagram

```text
  state change
       │
       ▼
  rebuild / diff widget|view tree
       │
       ▼
  render / commit
```

## Do This

Complete 19-01 Answers; study 19-02/19-03. Blind redo onLifecycle.

```bash
./scripts/run-lab.sh 19-01
```

## What You Should See

Renderer picks justified; resize+close gates; lifecycle actions.

## Explanation

SEO vs fidelity tradeoffs. requestClose(dirty) blocks quit. paused+upload checkpoints.

## Common Mistakes

Always Canvaskit; closing dirty without prompt; ignoring pause mid-upload.

## Extra Credit / Hard Mode

CI two renderers; HARD MODE 19-02+19-03.

After green: delete function/widget bodies (keep signatures + tests), wait 48h, re-implement **blind** until green again. That is the hard way.

## Checkpoint

1. Marketing site renderer?
2. dirty requestClose returns?
3. paused+uploadInFlight → ?

## Standards

**PRIMARY:** Flutter framework docs + [Flutter style guide](https://github.com/flutter/flutter/wiki/Style-Guide-for-Flutter-Repo); language floor = Dart spec.
Track catalog: [REFERENCES.md](../REFERENCES.md).
