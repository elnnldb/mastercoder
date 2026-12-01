//! Lab 00-01 — Image vs container
//!
//! **WHY:** Operators confuse image digests with running instances.
//! **WORKED EXAMPLE:** Image is immutable content; container is a named runtime binding.
//! **HARD MODE:** Wipe; rebuild Image/Container model + identity checks.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    pub name: String,
    pub digest: String,
    pub layers: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Container {
    pub id: String,
    pub image_digest: String,
    pub status: ContainerStatus,
    pub env: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContainerStatus {
    Created,
    Running,
    Exited,
}

impl Image {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.name.is_empty() {
            return Err("empty image name");
        }
        if !self.digest.starts_with("sha256:") || self.digest.len() < 15 {
            return Err("bad digest");
        }
        if self.layers.is_empty() {
            return Err("image needs ≥1 layer");
        }
        Ok(())
    }
}

/// A container always references an image digest — never mutates the image.
pub fn create_container(image: &Image, id: &str) -> Result<Container, &'static str> {
    image.validate()?;
    if id.is_empty() {
        return Err("empty container id");
    }
    Ok(Container {
        id: id.into(),
        image_digest: image.digest.clone(),
        status: ContainerStatus::Created,
        env: BTreeMap::new(),
    })
}

pub fn same_image(a: &Container, b: &Container) -> bool {
    a.image_digest == b.image_digest
}

#[cfg(test)]
mod tests {
    use super::*;

    fn demo_image() -> Image {
        Image {
            name: "app:1.0".into(),
            digest: "sha256:deadbeefcafebabe".into(),
            layers: vec!["sha256:layer0".into(), "sha256:layer1".into()],
        }
    }

    #[test]
    fn image_immutable_container_instance() {
        let img = demo_image();
        let c1 = create_container(&img, "c1").unwrap();
        let c2 = create_container(&img, "c2").unwrap();
        assert_eq!(c1.image_digest, img.digest);
        assert_ne!(c1.id, c2.id);
        assert!(same_image(&c1, &c2));
        assert_eq!(c1.status, ContainerStatus::Created);
    }

    #[test]
    fn rejects_bad_digest_and_empty_id() {
        let mut img = demo_image();
        img.digest = "notasha".into();
        assert!(create_container(&img, "x").is_err());
        let img = demo_image();
        assert!(create_container(&img, "").is_err());
    }

    #[test]
    fn image_needs_layers() {
        let img = Image {
            name: "x".into(),
            digest: "sha256:0123456789abcd".into(),
            layers: vec![],
        };
        assert_eq!(img.validate(), Err("image needs ≥1 layer"));
    }
}
