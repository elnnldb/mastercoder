//! Lab 00-01 — Library vs application
//!
//! **WHY:** Apps own `main` and process lifetime; libraries own a *stable surface*
//! that other teams compile against. Confusing the two leaks binary-only concerns
//! into the public API.
//! **WORKED EXAMPLE:** classify artifacts and compute a library fitness score.
//! **HARD MODE:** blank and rebuild; teach the difference in 3 minutes.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArtifactKind {
    Binary,
    Library,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Artifact {
    pub name: String,
    pub kind: ArtifactKind,
    pub exposes_main: bool,
    pub public_items: usize,
    pub depends_on_process_env: bool,
}

pub fn library_fitness(a: &Artifact) -> i32 {
    let mut score = 0;
    if a.kind == ArtifactKind::Library {
        score += 2;
    }
    if !a.exposes_main {
        score += 2;
    }
    if !a.depends_on_process_env {
        score += 2;
    }
    if a.public_items > 0 && a.public_items < 80 {
        score += 1;
    }
    score
}

pub fn is_library_shaped(a: &Artifact) -> bool {
    a.kind == ArtifactKind::Library && !a.exposes_main && library_fitness(a) >= 5
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_fails_library_shape() {
        let app = Artifact {
            name: "cli".into(),
            kind: ArtifactKind::Binary,
            exposes_main: true,
            public_items: 0,
            depends_on_process_env: true,
        };
        assert!(!is_library_shaped(&app));
        assert!(library_fitness(&app) < 5);
    }

    #[test]
    fn sdk_crate_passes() {
        let lib = Artifact {
            name: "acme-sdk".into(),
            kind: ArtifactKind::Library,
            exposes_main: false,
            public_items: 24,
            depends_on_process_env: false,
        };
        assert!(is_library_shaped(&lib));
        assert!(library_fitness(&lib) >= 5);
    }
}
