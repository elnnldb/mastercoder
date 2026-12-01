# Containers / Kubernetes — hardcore **core models** (Rust)

Become expert at **containers & Kubernetes fundamentals** in Rust: image vs
container vs pod, OCI layer digests & config fields, cgroup memory/CPU gates,
PodSpec IR (ports/env), liveness/readiness probes, requests/limits & QoS,
Service selectors & endpoints, Ingress host/path routing, ConfigMap mounts &
Secret log redaction, NetworkPolicy allow sketches, HPA replica compute,
rolling maxSurge/maxUnavailable, PDB disruption gates, RBAC Role/RoleBinding,
scheduler resource-fit & nodeSelector, and rollout status gates — all
**host-testable without a cluster or Docker daemon**.

> Real clusters (kube-apiserver, containerd/CRI-O, Docker) are industry
> references — **not** required for these labs. Focus is portable **core**
> mental models and algorithms.

## Links

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)

```bash
cd mastercoder/systems/containers-k8s
make lab 00-01
cargo test --workspace --lib
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [Containers mindset](./00-containers-mindset/) | Image vs container; pod concept |
| 01 | [OCI image config](./01-oci-image-config-sketch/) | Layer digests; config.json fields |
| 02 | [Cgroup limits](./02-cgroup-limit-sketch/) | Memory/CPU limit gates |
| 03 | [Pod spec IR](./03-pod-spec-ir/) | Containers, ports, env IR |
| 04 | [Probes](./04-probes-liveness-readiness/) | Liveness + readiness |
| 05 | [Resources](./05-resources-requests-limits/) | Requests/limits + QoS |
| 06 | [Service ClusterIP](./06-service-clusterip-sketch/) | Selector → endpoints |
| 07 | [Ingress routing](./07-ingress-path-route-sketch/) | Path prefix + host |
| 08 | [ConfigMap/Secret](./08-configmap-secret-mount-sketch/) | Mount + secret redact |
| 09 | [NetworkPolicy](./09-network-policy-allow-sketch/) | Pod selector + ingress eval |
| 10 | [HPA replicas](./10-hpa-replica-compute-sketch/) | Util → replicas + clamp |
| 11 | [Rolling update](./11-rolling-update-surge-unavailable/) | maxSurge / maxUnavailable |
| 12 | [PDB gate](./12-pdb-disruption-gate/) | minAvailable disruption |
| 13 | [RBAC](./13-rbac-rolebinding-sketch/) | Role rules + binding subject |
| 14 | [Scheduler](./14-scheduler-predicates-sketch/) | Resource fit + nodeSelector |
| 15 | [Rollout status](./15-delivery-rollout-status-gate/) | Progress + status gate |

## Rules

- Rust only; domain track policy.
- Host tests only — no cluster / Docker daemon required.
- Real algorithms in labs (selectors, HPA math, surge budgets, RBAC match).
- Complete reference labs — blank & rebuild yourself (LTHW).
- Defensive/ops focus — Secret values never logged.
