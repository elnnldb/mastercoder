//! Lab 08-01 — ConfigMap mount
//!
//! **WHY:** ConfigMap keys project to file paths under a mount root.
//! **WORKED EXAMPLE:** Build mount map from ConfigMap data.
//! **HARD MODE:** Wipe; rebuild project_configmap.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigMap {
    pub name: String,
    pub data: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MountedFile {
    pub path: String,
    pub content: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MountError {
    EmptyName,
    EmptyKey,
    EmptyMountPath,
}

pub fn project_configmap(cm: &ConfigMap, mount_path: &str) -> Result<Vec<MountedFile>, MountError> {
    if cm.name.is_empty() {
        return Err(MountError::EmptyName);
    }
    if mount_path.is_empty() {
        return Err(MountError::EmptyMountPath);
    }
    let root = mount_path.trim_end_matches('/');
    let mut out = Vec::new();
    for (k, v) in &cm.data {
        if k.is_empty() || k.contains('/') {
            return Err(MountError::EmptyKey);
        }
        out.push(MountedFile {
            path: format!("{root}/{k}"),
            content: v.clone(),
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projects_keys_as_files() {
        let mut data = BTreeMap::new();
        data.insert("app.conf".into(), "x=1".into());
        data.insert("feature".into(), "on".into());
        let cm = ConfigMap { name: "cfg".into(), data };
        let files = project_configmap(&cm, "/etc/config").unwrap();
        assert_eq!(files.len(), 2);
        assert!(files.iter().any(|f| f.path == "/etc/config/app.conf" && f.content == "x=1"));
    }

    #[test]
    fn rejects_bad_inputs() {
        let cm = ConfigMap { name: "".into(), data: BTreeMap::new() };
        assert_eq!(project_configmap(&cm, "/x"), Err(MountError::EmptyName));
        let cm = ConfigMap { name: "c".into(), data: BTreeMap::new() };
        assert_eq!(project_configmap(&cm, ""), Err(MountError::EmptyMountPath));
    }
}
