# Learn the Hard Way — containers / Kubernetes (core)

Every lab is a **complete, annotated example** with `#[cfg(test)]`.

```
1. READ   LESSON.md + lab header
2. RUN    make lab XX-YY   # or cargo test -p <crate>
3. TRACE  digests / selectors / HPA / surge on paper
4. BLANK  delete bodies
5. BUILD  re-implement until green
6. TEACH  explain; mark TRACK.md
7. WAIT   48h → blind redo
```

**Hardcore = example → understanding → deletion → reconstruction.**

Stay on **containers/K8s core**: OCI Image Spec digests/config, Kubernetes API
concepts (Pod, Service, Ingress, NetPol, HPA, PDB, RBAC, Deployment status),
CRI vocabulary — not product lock-in, not live clusters, not exploit kits.
