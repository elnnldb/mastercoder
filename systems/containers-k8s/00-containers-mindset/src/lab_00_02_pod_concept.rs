//! Lab 00-02 — Pod concept
//!
//! **WHY:** K8s schedules pods, not naked containers — shared net/volume namespace.
//! **WORKED EXAMPLE:** Pod groups containers with shared IP + volume mounts.
//! **HARD MODE:** Wipe; rebuild Pod IR + sharing invariants.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PodContainer {
    pub name: String,
    pub image: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VolumeMount {
    pub name: String,
    pub mount_path: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pod {
    pub name: String,
    pub containers: Vec<PodContainer>,
    pub shared_ip: Option<String>,
    pub volumes: Vec<VolumeMount>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PodError {
    EmptyName,
    NoContainers,
    DuplicateContainer,
    DuplicateMountPath,
}

pub fn validate_pod(pod: &Pod) -> Result<(), PodError> {
    if pod.name.is_empty() {
        return Err(PodError::EmptyName);
    }
    if pod.containers.is_empty() {
        return Err(PodError::NoContainers);
    }
    let mut seen = Vec::new();
    for c in &pod.containers {
        if seen.contains(&c.name) {
            return Err(PodError::DuplicateContainer);
        }
        seen.push(c.name.clone());
    }
    let mut paths = Vec::new();
    for v in &pod.volumes {
        if paths.contains(&v.mount_path) {
            return Err(PodError::DuplicateMountPath);
        }
        paths.push(v.mount_path.clone());
    }
    Ok(())
}

/// All containers in a running pod share one IP (pause/infra pattern).
pub fn assign_shared_ip(pod: &mut Pod, ip: &str) -> Result<(), PodError> {
    validate_pod(pod)?;
    if ip.is_empty() {
        return Err(PodError::EmptyName);
    }
    pod.shared_ip = Some(ip.into());
    Ok(())
}

pub fn container_count(pod: &Pod) -> usize {
    pod.containers.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Pod {
        Pod {
            name: "web".into(),
            containers: vec![
                PodContainer { name: "app".into(), image: "app:1".into() },
                PodContainer { name: "sidecar".into(), image: "proxy:1".into() },
            ],
            shared_ip: None,
            volumes: vec![VolumeMount {
                name: "data".into(),
                mount_path: "/data".into(),
            }],
        }
    }

    #[test]
    fn pod_shares_ip_across_containers() {
        let mut p = sample();
        assign_shared_ip(&mut p, "10.0.0.5").unwrap();
        assert_eq!(p.shared_ip.as_deref(), Some("10.0.0.5"));
        assert_eq!(container_count(&p), 2);
    }

    #[test]
    fn rejects_duplicate_container_names() {
        let mut p = sample();
        p.containers.push(PodContainer {
            name: "app".into(),
            image: "x".into(),
        });
        assert_eq!(validate_pod(&p), Err(PodError::DuplicateContainer));
    }

    #[test]
    fn rejects_empty_and_no_containers() {
        let mut p = sample();
        p.name.clear();
        assert_eq!(validate_pod(&p), Err(PodError::EmptyName));
        p = sample();
        p.containers.clear();
        assert_eq!(validate_pod(&p), Err(PodError::NoContainers));
    }
}
