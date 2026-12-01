# Learn the Hard Way — health check & monitoring

Every lab is a **complete, annotated example** with `#[cfg(test)]`.

```
1. READ   LESSON.md + lab header
2. RUN    make lab XX-YY   # or cargo test -p <crate>
3. TRACE  probe/metric/SLO paths on paper
4. BLANK  delete bodies
5. BUILD  re-implement until green
6. TEACH  explain; mark TRACK.md
7. WAIT   48h → blind redo
```

**Hardcore = example → understanding → deletion → reconstruction.**

Stay on **vendor-neutral contracts**: Kubernetes probe semantics,
Prometheus exposition, OpenMetrics types, SRE SLI/SLO/error budget —
not vendor dashboards or paging product lock-in.
