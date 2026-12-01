# Start here

Goal: **hardcore mastery** of **containers & Kubernetes mental models** — OCI
images vs containers, PodSpec IR, cgroup limits, probes, requests/limits/QoS,
Services/Endpoints, Ingress routing, ConfigMap/Secret mounts (with secret
redaction), NetworkPolicy allow sketches, HPA replica math, rolling
surge/unavailable, PDBs, RBAC Role/RoleBinding, scheduler predicates, and
rollout status gates — learn the hard way in Rust.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## Scope

This track is **host-testable without a real cluster or Docker daemon**. OCI,
Kubernetes API, and CRI are industry vocabulary — labs focus on portable
**core** algorithms and IR.

## Session 1

```bash
cd mastercoder/systems/containers-k8s
make lab 00-01
# or: cargo test -p m00_containers_mindset --lib
```

1. Skim `HARDCORE_PROGRAMMER.md`
2. Read `00-containers-mindset/LESSON.md`
3. Study and re-type `00-01` / next lab
4. Mark `progress/TRACK.md` only when you can teach it

## Path

```
00–04   mindset → OCI → cgroup → PodSpec → probes
05–09   resources/QoS → Service → Ingress → Config/Secret → NetPol
10–14   HPA → rolling → PDB → RBAC → scheduler predicates
15      delivery rollout status gate
projects/  proof
```

## Next action

Open `00-containers-mindset/src/lab_00_01_image_vs_container.rs`, run `make lab 00-01`, blank and rebuild.
