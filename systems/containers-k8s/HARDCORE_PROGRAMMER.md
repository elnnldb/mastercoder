# Hardcore programmer alignment — containers / Kubernetes (core)

Not “kubectl apply and pray.” **Own the mental models** — OCI image digests,
PodSpec IR, cgroup gates, probes, QoS, Service selectors, Ingress routing,
ConfigMap/Secret projection (with redaction), NetworkPolicy allow, HPA math,
rolling surge/unavailable, PDBs, RBAC Role/RoleBinding, scheduler predicates,
rollout status gates.

## Scope wall

| In scope (labs) | Later / out of lab scope |
|-----------------|--------------------------|
| Image vs container vs pod IR | Live Docker / containerd daemon |
| Layer digest chaining + config fields | Full OCI registry push/pull |
| Memory/CPU cgroup limit gates | Real cgroupfs mounts |
| Probe delay/threshold sketches | Full kubelet probe runners |
| Requests/limits + QoS class | Full kube-scheduler scoring |
| Service selector → endpoints | kube-proxy / iptables / eBPF |
| Ingress host/path match | Full ingress-controller products |
| ConfigMap mount + Secret redact | Live Secret encryption at rest |
| NetPol ingress allow eval | CNI dataplane (Calico/Cilium) |
| HPA util → replicas + clamp | Metrics server / custom metrics |
| maxSurge / maxUnavailable math | Full Deployment controller |
| PDB minAvailable disruption | Eviction API + drain controllers |
| Role rules + binding subjects | Full Aggregated API / webhook authz |
| Resource fit + nodeSelector | Affinity/taints/priorities |
| Rollout progress + status gate | Argo/Flux progressive delivery |

## How the pieces fit

```
00 Mindset ──► 01 OCI ──► 02 cgroup ──► 03 PodSpec ──► 04 Probes
        │
        └──── 05 Resources ──► 06 Service ──► 07 Ingress ──► 08 Config/Secret ──► 09 NetPol
                              │
         10 HPA ──► 11 Rolling ──► 12 PDB ──► 13 RBAC ──► 14 Scheduler ──► 15 Rollout
```

| Concern | Modules | Expert bar |
|---------|---------|------------|
| Runtime identity | 00–02 | Image ≠ container; digests; cgroup caps |
| Workload IR | 03–05 | PodSpec, probes, requests/limits/QoS |
| Traffic | 06–07, 09 | Selectors, endpoints, Ingress, NetPol |
| Config hygiene | 08 | Mount + never log secrets |
| Scale / change | 10–12, 15 | HPA, surge, PDB, rollout gate |
| Control plane | 13–14 | RBAC match; schedule predicates |

## Tooling

| Command | Purpose |
|---------|---------|
| `make lab 00-01` | Test one lab filter |
| `./scripts/run-lab.sh 00-01` | Same |
| `make test` / `cargo test --workspace --lib` | All modules |
| `make progress` | TRACK reminder |

## Capstones

See [`projects/README.md`](./projects/README.md).
