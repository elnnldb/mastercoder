# Learn the Hard Way — Assembly

Every lab is a **complete, annotated example** (C harness + `.S` where the ISA matters).

```
1. READ   LESSON.md + lab header
2. RUN    make lab ID=XX-YY
3. TRACE  registers / stack on paper
4. BLANK  delete function bodies (keep decls)
5. BUILD  re-implement until green
6. TEACH  explain; mark TRACK.md
7. WAIT   48h → blind redo
```

**Hardcore = example → understanding → deletion → reconstruction.**

On Darwin arm64, symbols called from C need a leading `_` in `.S` (`_add_u64`).
