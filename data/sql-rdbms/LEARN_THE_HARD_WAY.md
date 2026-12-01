# Learn the Hard Way — SQL / RDBMS

Every lab is a **complete, annotated example** with `#[cfg(test)]`.

```
1. READ   LESSON.md + lab header
2. RUN    make lab XX-YY   # or cargo test -p <crate>
3. TRACE  join / visibility / WAL / pool on paper
4. BLANK  delete bodies
5. BUILD  re-implement until green
6. TEACH  explain; mark TRACK.md
7. WAIT   48h → blind redo
```

**Hardcore = example → understanding → deletion → reconstruction.**

Stay on **host-testable SQL/RDBMS mental models**: ANSI isolation vocabulary,
Postgres concepts (MVCC, WAL, checkpoints, PITR), OWASP SQLi **defensive**
guidance — not live clusters, exploit kits, or vendor lock-in.
