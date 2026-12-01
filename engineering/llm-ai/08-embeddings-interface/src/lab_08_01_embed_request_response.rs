//! Lab 08-01 — EmbedRequest / EmbedResponse interface
//!
//! **WHY:** Embedding providers share a request/response shape; mock locally.
//! **WORKED EXAMPLE:** Typed request/response + mock embedder.
//! **HARD MODE:** Wipe; rebuild interface + mock.
//! No model download — fixture vectors only.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmbedRequest {
    pub model: String,
    pub inputs: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EmbedResponse {
    pub model: String,
    pub vectors: Vec<Vec<f32>>,
}

pub trait Embedder {
    fn embed(&self, req: &EmbedRequest) -> Result<EmbedResponse, String>;
}

pub struct FixtureEmbedder {
    pub dim: usize,
}

impl Embedder for FixtureEmbedder {
    fn embed(&self, req: &EmbedRequest) -> Result<EmbedResponse, String> {
        if req.inputs.is_empty() {
            return Err("empty inputs".into());
        }
        let vectors = req
            .inputs
            .iter()
            .map(|s| {
                let mut v = vec![0.0f32; self.dim];
                if self.dim > 0 {
                    v[0] = s.len() as f32;
                }
                v
            })
            .collect();
        Ok(EmbedResponse {
            model: req.model.clone(),
            vectors,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mock_embeds_batch() {
        let e = FixtureEmbedder { dim: 4 };
        let req = EmbedRequest {
            model: "toy".into(),
            inputs: vec!["ab".into(), "abcd".into()],
        };
        let resp = e.embed(&req).unwrap();
        assert_eq!(resp.vectors.len(), 2);
        assert_eq!(resp.vectors[0].len(), 4);
        assert_eq!(resp.vectors[0][0], 2.0);
        assert_eq!(resp.vectors[1][0], 4.0);
    }

    #[test]
    fn empty_inputs_err() {
        let e = FixtureEmbedder { dim: 2 };
        let req = EmbedRequest {
            model: "toy".into(),
            inputs: vec![],
        };
        assert!(e.embed(&req).is_err());
    }
}
