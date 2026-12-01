//! RAG pipeline sim — chunk → embed fixture → top-k → prompt assemble.
//! Host-only fixtures/mocks — no model download / GPU training.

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

/// Deterministic fixture embedder: dim vectors with text-length / char-hash features.
pub struct FixtureEmbedder {
    pub dim: usize,
}

impl Embedder for FixtureEmbedder {
    fn embed(&self, req: &EmbedRequest) -> Result<EmbedResponse, String> {
        if req.inputs.is_empty() {
            return Err("empty inputs".into());
        }
        if self.dim == 0 {
            return Err("dim must be > 0".into());
        }
        let vectors = req
            .inputs
            .iter()
            .map(|s| fixture_vector(s, self.dim))
            .collect();
        Ok(EmbedResponse {
            model: req.model.clone(),
            vectors,
        })
    }
}

fn fixture_vector(s: &str, dim: usize) -> Vec<f32> {
    let mut v = vec![0.0f32; dim];
    v[0] = s.len() as f32;
    if dim > 1 {
        let mut h = 0u32;
        for c in s.chars() {
            h = h.wrapping_mul(31).wrapping_add(c as u32);
        }
        v[1] = (h % 1000) as f32 / 1000.0;
    }
    for (i, c) in s.chars().take(dim.saturating_sub(2)).enumerate() {
        v[i + 2] = (c as u32 % 26) as f32 / 26.0;
    }
    v
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DimError {
    Empty,
    Mismatch {
        expected: usize,
        got: usize,
        index: usize,
    },
}

pub fn check_dims(expected: usize, vectors: &[Vec<f32>]) -> Result<(), DimError> {
    if vectors.is_empty() {
        return Err(DimError::Empty);
    }
    for (i, v) in vectors.iter().enumerate() {
        if v.len() != expected {
            return Err(DimError::Mismatch {
                expected,
                got: v.len(),
                index: i,
            });
        }
    }
    Ok(())
}

pub fn chunk_fixed(text: &str, size: usize) -> Vec<String> {
    if size == 0 {
        return vec![];
    }
    let chars: Vec<char> = text.chars().collect();
    if chars.is_empty() {
        return vec![];
    }
    chars.chunks(size).map(|c| c.iter().collect()).collect()
}

pub fn chunk_overlap(text: &str, size: usize, overlap: usize) -> Vec<String> {
    if size == 0 || overlap >= size {
        return vec![];
    }
    let chars: Vec<char> = text.chars().collect();
    if chars.is_empty() {
        return vec![];
    }
    let stride = size - overlap;
    let mut out = Vec::new();
    let mut start = 0usize;
    while start < chars.len() {
        let end = (start + size).min(chars.len());
        out.push(chars[start..end].iter().collect());
        if end == chars.len() {
            break;
        }
        start += stride;
    }
    out
}

pub fn cosine(a: &[f32], b: &[f32]) -> Option<f32> {
    if a.len() != b.len() || a.is_empty() {
        return None;
    }
    let dot: f32 = a.iter().zip(b).map(|(x, y)| x * y).sum();
    let na = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let nb = b.iter().map(|x| x * x).sum::<f32>().sqrt();
    if na == 0.0 || nb == 0.0 {
        return None;
    }
    Some(dot / (na * nb))
}

#[derive(Debug, Clone, PartialEq)]
pub struct Hit {
    pub id: String,
    pub score: f32,
    pub text: String,
}

pub fn top_k(query: &[f32], docs: &[(String, String, Vec<f32>)], k: usize) -> Vec<Hit> {
    let mut hits: Vec<Hit> = docs
        .iter()
        .filter_map(|(id, text, v)| {
            cosine(query, v).map(|score| Hit {
                id: id.clone(),
                score,
                text: text.clone(),
            })
        })
        .collect();
    hits.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
    hits.truncate(k);
    hits
}

pub fn assemble_prompt(question: &str, hits: &[Hit]) -> String {
    let mut ctx = String::new();
    for (i, h) in hits.iter().enumerate() {
        ctx.push_str(&format!("[{}] {}\n", i + 1, h.text));
    }
    format!("Context:\n{ctx}\nQuestion: {question}\nAnswer:")
}

/// End-to-end: overlap-chunk → fixture embed → dim check → top-k → prompt.
pub fn rag_answer_fixture(
    corpus: &str,
    question: &str,
    chunk_size: usize,
    overlap: usize,
    dim: usize,
    k: usize,
) -> Result<String, String> {
    let chunks = chunk_overlap(corpus, chunk_size, overlap);
    if chunks.is_empty() {
        return Err("no chunks".into());
    }
    let embedder = FixtureEmbedder { dim };
    let chunk_resp = embedder.embed(&EmbedRequest {
        model: "fixture".into(),
        inputs: chunks.clone(),
    })?;
    check_dims(dim, &chunk_resp.vectors).map_err(|e| format!("{e:?}"))?;
    let q_resp = embedder.embed(&EmbedRequest {
        model: "fixture".into(),
        inputs: vec![question.to_string()],
    })?;
    check_dims(dim, &q_resp.vectors).map_err(|e| format!("{e:?}"))?;
    let docs: Vec<(String, String, Vec<f32>)> = chunks
        .into_iter()
        .zip(chunk_resp.vectors)
        .enumerate()
        .map(|(i, (text, vec))| (format!("c{i}"), text, vec))
        .collect();
    let hits = top_k(&q_resp.vectors[0], &docs, k);
    Ok(assemble_prompt(question, &hits))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_and_overlap_chunking() {
        assert_eq!(
            chunk_fixed("abcdefgh", 4),
            vec!["abcd".to_string(), "efgh".to_string()]
        );
        let chunks = chunk_overlap("abcdefgh", 4, 2);
        assert_eq!(chunks[0], "abcd");
        assert_eq!(chunks[1], "cdef");
    }

    #[test]
    fn fixture_embedder_dim_check() {
        let e = FixtureEmbedder { dim: 4 };
        let resp = e
            .embed(&EmbedRequest {
                model: "toy".into(),
                inputs: vec!["ab".into(), "abcd".into()],
            })
            .unwrap();
        assert!(check_dims(4, &resp.vectors).is_ok());
        assert_eq!(
            check_dims(2, &[vec![1.0], vec![1.0, 2.0]]),
            Err(DimError::Mismatch {
                expected: 2,
                got: 1,
                index: 0
            })
        );
    }

    #[test]
    fn cosine_top_k_retrieve() {
        let q = vec![1.0, 0.0];
        let docs = vec![
            ("far".into(), "x".into(), vec![0.0, 1.0]),
            ("near".into(), "y".into(), vec![0.9, 0.1]),
            ("mid".into(), "z".into(), vec![0.5, 0.5]),
        ];
        let hits = top_k(&q, &docs, 2);
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].id, "near");
        assert!(hits[0].score >= hits[1].score);
    }

    #[test]
    fn assemble_prompt_includes_context_and_question() {
        let hits = vec![Hit {
            id: "c0".into(),
            score: 0.9,
            text: "cats sleep".into(),
        }];
        let p = assemble_prompt("do cats sleep?", &hits);
        assert!(p.contains("cats sleep"));
        assert!(p.contains("do cats sleep?"));
        assert!(p.contains("Answer:"));
    }

    #[test]
    fn end_to_end_pipeline() {
        let corpus = "The quick brown fox jumps over the lazy dog. Cats prefer warm windowsills.";
        let prompt = rag_answer_fixture(corpus, "Where do cats prefer?", 20, 4, 8, 2).unwrap();
        assert!(prompt.contains("Question: Where do cats prefer?"));
        assert!(prompt.starts_with("Context:"));
    }
}
