//! Lab 01-02 — Config JSON fields
//!
//! **WHY:** OCI image config carries Entrypoint/Cmd/Env/WorkingDir for the runtime.
//! **WORKED EXAMPLE:** Validate + materialize process args from config fields.
//! **HARD MODE:** Wipe; rebuild config validate + argv.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageConfig {
    pub entrypoint: Vec<String>,
    pub cmd: Vec<String>,
    pub env: Vec<String>,
    pub working_dir: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigError {
    EmptyProcess,
    BadEnv,
    BadWorkingDir,
}

pub fn validate_config(cfg: &ImageConfig) -> Result<(), ConfigError> {
    if cfg.entrypoint.is_empty() && cfg.cmd.is_empty() {
        return Err(ConfigError::EmptyProcess);
    }
    for e in &cfg.env {
        if !e.contains('=') || e.starts_with('=') {
            return Err(ConfigError::BadEnv);
        }
    }
    if !cfg.working_dir.is_empty() && !cfg.working_dir.starts_with('/') {
        return Err(ConfigError::BadWorkingDir);
    }
    Ok(())
}

/// OCI: argv = entrypoint + cmd (cmd is default args).
pub fn process_argv(cfg: &ImageConfig) -> Result<Vec<String>, ConfigError> {
    validate_config(cfg)?;
    let mut argv = cfg.entrypoint.clone();
    argv.extend(cfg.cmd.iter().cloned());
    Ok(argv)
}

pub fn env_map(cfg: &ImageConfig) -> Result<Vec<(String, String)>, ConfigError> {
    validate_config(cfg)?;
    let mut out = Vec::new();
    for e in &cfg.env {
        let (k, v) = e.split_once('=').ok_or(ConfigError::BadEnv)?;
        out.push((k.into(), v.into()));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok_cfg() -> ImageConfig {
        ImageConfig {
            entrypoint: vec!["/app".into()],
            cmd: vec!["--port".into(), "8080".into()],
            env: vec!["PATH=/usr/bin".into(), "APP=web".into()],
            working_dir: "/app".into(),
        }
    }

    #[test]
    fn argv_entrypoint_plus_cmd() {
        let argv = process_argv(&ok_cfg()).unwrap();
        assert_eq!(argv, vec!["/app", "--port", "8080"]);
    }

    #[test]
    fn parses_env_pairs() {
        let m = env_map(&ok_cfg()).unwrap();
        assert_eq!(m[0], ("PATH".into(), "/usr/bin".into()));
        assert_eq!(m.len(), 2);
    }

    #[test]
    fn rejects_empty_process_and_bad_env() {
        let mut c = ok_cfg();
        c.entrypoint.clear();
        c.cmd.clear();
        assert_eq!(validate_config(&c), Err(ConfigError::EmptyProcess));
        c = ok_cfg();
        c.env.push("NOEQUALS".into());
        assert_eq!(validate_config(&c), Err(ConfigError::BadEnv));
    }

    #[test]
    fn working_dir_must_be_absolute_when_set() {
        let mut c = ok_cfg();
        c.working_dir = "relative".into();
        assert_eq!(validate_config(&c), Err(ConfigError::BadWorkingDir));
    }
}
