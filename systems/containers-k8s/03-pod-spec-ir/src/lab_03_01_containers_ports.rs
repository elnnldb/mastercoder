//! Lab 03-01 — Containers & ports
//!
//! **WHY:** PodSpec must declare unique container names and valid ports.
//! **WORKED EXAMPLE:** Validate container list + port ranges / uniqueness.
//! **HARD MODE:** Wipe; rebuild PodSpec port validator.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContainerPort {
    pub name: Option<String>,
    pub container_port: u16,
    pub protocol: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Container {
    pub name: String,
    pub image: String,
    pub ports: Vec<ContainerPort>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpecError {
    EmptyContainers,
    DuplicateName,
    BadPort,
    DuplicatePort,
    BadProtocol,
}

pub fn validate_containers(containers: &[Container]) -> Result<(), SpecError> {
    if containers.is_empty() {
        return Err(SpecError::EmptyContainers);
    }
    let mut names = Vec::new();
    for c in containers {
        if c.name.is_empty() || names.contains(&c.name) {
            return Err(SpecError::DuplicateName);
        }
        names.push(c.name.clone());
        let mut ports = Vec::new();
        for p in &c.ports {
            if p.container_port == 0 {
                return Err(SpecError::BadPort);
            }
            let proto = p.protocol.to_ascii_uppercase();
            if proto != "TCP" && proto != "UDP" {
                return Err(SpecError::BadProtocol);
            }
            let key = (p.container_port, proto);
            if ports.contains(&key) {
                return Err(SpecError::DuplicatePort);
            }
            ports.push(key);
        }
    }
    Ok(())
}

pub fn all_ports(containers: &[Container]) -> Vec<u16> {
    containers
        .iter()
        .flat_map(|c| c.ports.iter().map(|p| p.container_port))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctr(name: &str, ports: &[(u16, &str)]) -> Container {
        Container {
            name: name.into(),
            image: "img".into(),
            ports: ports
                .iter()
                .map(|(p, proto)| ContainerPort {
                    name: None,
                    container_port: *p,
                    protocol: (*proto).into(),
                })
                .collect(),
        }
    }

    #[test]
    fn accepts_unique_ports() {
        let cs = vec![ctr("app", &[(8080, "TCP")]), ctr("metrics", &[(9090, "TCP")])];
        assert!(validate_containers(&cs).is_ok());
        assert_eq!(all_ports(&cs), vec![8080, 9090]);
    }

    #[test]
    fn rejects_dup_name_and_port() {
        let bad = vec![ctr("app", &[(80, "TCP")]), ctr("app", &[(81, "TCP")])];
        assert_eq!(validate_containers(&bad), Err(SpecError::DuplicateName));
        let bad = vec![ctr("app", &[(80, "TCP"), (80, "TCP")])];
        assert_eq!(validate_containers(&bad), Err(SpecError::DuplicatePort));
    }

    #[test]
    fn rejects_zero_and_bad_proto() {
        assert_eq!(
            validate_containers(&[ctr("a", &[(0, "TCP")])]),
            Err(SpecError::BadPort)
        );
        assert_eq!(
            validate_containers(&[ctr("a", &[(80, "SCTP")])]),
            Err(SpecError::BadProtocol)
        );
    }
}
