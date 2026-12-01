# Learn the Hard Way — Game development (engine core)

Every lab is a **complete, annotated example** with `#[cfg(test)]`.

```
1. READ   LESSON.md + lab header
2. RUN    make lab XX-YY   # or cargo test -p <crate>
3. TRACE  math / loop / ECS / collision on paper
4. BLANK  delete bodies
5. BUILD  re-implement until green
6. TEACH  explain; mark TRACK.md
7. WAIT   48h → blind redo
```

**Hardcore = example → understanding → deletion → reconstruction.**

Stay on **engine core**: Fix Your Timestep!, IEEE 754, glTF as asset IR,
data-oriented ECS concepts, snapshot interpolation — not engine-UI clickops.
