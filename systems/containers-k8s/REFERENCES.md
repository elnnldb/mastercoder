# Standards & references — containers / Kubernetes (core)

| Module | Standard / doc | Notes |
|--------|----------------|-------|
| `00-containers-mindset` | OCI Image Spec; Kubernetes Pod; CRI | Image vs container vs pod |
| `01-oci-image-config-sketch` | **OCI Image Spec** (layers, config, digests) | Content-addressed layers |
| `02-cgroup-limit-sketch` | cgroup v2; K8s resource limits | Memory/CPU gates |
| `03-pod-spec-ir` | **Kubernetes API** PodSpec | Containers, ports, env |
| `04-probes-liveness-readiness` | Kubernetes probes | Liveness / readiness |
| `05-resources-requests-limits` | Kubernetes resources + QoS | Requests/limits |
| `06-service-clusterip-sketch` | Kubernetes Service / Endpoints | Label selectors |
| `07-ingress-path-route-sketch` | Kubernetes Ingress | Host + path |
| `08-configmap-secret-mount-sketch` | ConfigMap / Secret | Mount + redact |
| `09-network-policy-allow-sketch` | Kubernetes NetworkPolicy | Ingress allow |
| `10-hpa-replica-compute-sketch` | HorizontalPodAutoscaler | Util → replicas |
| `11-rolling-update-surge-unavailable` | Deployment rollingUpdate | maxSurge / maxUnavailable |
| `12-pdb-disruption-gate` | PodDisruptionBudget | minAvailable |
| `13-rbac-rolebinding-sketch` | **Kubernetes RBAC** Role / RoleBinding | Rules + subjects |
| `14-scheduler-predicates-sketch` | kube-scheduler predicates | Fit + nodeSelector |
| `15-delivery-rollout-status-gate` | Deployment status / conditions | Progress + Ready gate |

Primary anchors:

- **[OCI Image Spec](https://github.com/opencontainers/image-spec)** — media types, manifests, configs, layer digests
- **[Kubernetes API concepts](https://kubernetes.io/docs/concepts/)** — Pod, Service, Ingress, NetworkPolicy, HPA, PDB, Deployment
- **[CRI](https://kubernetes.io/docs/concepts/architecture/cri/)** — container runtime interface vocabulary (labs do **not** require a live runtime)
- **[Kubernetes RBAC](https://kubernetes.io/docs/reference/access-authn-authz/rbac/)** — Role, ClusterRole, RoleBinding, subjects, verbs
