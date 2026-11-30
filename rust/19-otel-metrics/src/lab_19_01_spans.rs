//! Lab 19-01 — Tracing-style span façade
//!
//! # Learn the hard way
//!
//! Spans without end() leak intent. Attributes after end are silent bugs.
//! Keep an in-process recorder so tests assert structure without exporters.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpanStatus {
    Ok,
    Error,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FinishedSpan {
    pub name: String,
    pub parent_id: Option<u64>,
    pub id: u64,
    pub attributes: HashMap<String, String>,
    pub events: Vec<String>,
    pub status: SpanStatus,
}

#[derive(Clone, Default)]
pub struct SpanRecorder {
    inner: Arc<Mutex<RecorderInner>>,
}

#[derive(Default)]
struct RecorderInner {
    next_id: u64,
    finished: Vec<FinishedSpan>,
}

impl SpanRecorder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn start(&self, name: impl Into<String>, parent_id: Option<u64>) -> Span {
        let mut g = self.inner.lock().expect("recorder lock");
        g.next_id += 1;
        Span {
            recorder: self.clone(),
            id: g.next_id,
            parent_id,
            name: name.into(),
            attributes: HashMap::new(),
            events: Vec::new(),
            ended: false,
        }
    }

    pub fn finished(&self) -> Vec<FinishedSpan> {
        self.inner.lock().expect("recorder lock").finished.clone()
    }
}

pub struct Span {
    recorder: SpanRecorder,
    id: u64,
    parent_id: Option<u64>,
    name: String,
    attributes: HashMap<String, String>,
    events: Vec<String>,
    ended: bool,
}

impl Span {
    pub fn id(&self) -> u64 {
        self.id
    }

    pub fn set_attr(&mut self, key: impl Into<String>, value: impl Into<String>) {
        if self.ended {
            return;
        }
        self.attributes.insert(key.into(), value.into());
    }

    pub fn add_event(&mut self, name: impl Into<String>) {
        if self.ended {
            return;
        }
        self.events.push(name.into());
    }

    pub fn end(mut self, status: SpanStatus) {
        self.finish(status);
    }

    fn finish(&mut self, status: SpanStatus) {
        if self.ended {
            return;
        }
        self.ended = true;
        let finished = FinishedSpan {
            name: self.name.clone(),
            parent_id: self.parent_id,
            id: self.id,
            attributes: self.attributes.clone(),
            events: self.events.clone(),
            status,
        };
        self.recorder
            .inner
            .lock()
            .expect("recorder lock")
            .finished
            .push(finished);
    }
}

impl Drop for Span {
    fn drop(&mut self) {
        // Unfinished spans still record as Error so leaks are visible in tests.
        if !self.ended {
            self.finish(SpanStatus::Error);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parent_child_and_attrs() {
        let rec = SpanRecorder::new();
        let mut root = rec.start("http.request", None);
        root.set_attr("method", "GET");
        let parent = root.id();
        {
            let mut child = rec.start("db.query", Some(parent));
            child.add_event("rows");
            child.end(SpanStatus::Ok);
        }
        root.end(SpanStatus::Ok);

        let done = rec.finished();
        assert_eq!(done.len(), 2);
        assert_eq!(done[0].name, "db.query");
        assert_eq!(done[0].parent_id, Some(parent));
        assert_eq!(done[0].events, vec!["rows".to_string()]);
        assert_eq!(done[1].name, "http.request");
        assert_eq!(
            done[1].attributes.get("method").map(String::as_str),
            Some("GET")
        );
        assert_eq!(done[1].status, SpanStatus::Ok);
    }

    #[test]
    fn drop_without_end_is_error() {
        let rec = SpanRecorder::new();
        {
            let _s = rec.start("leaky", None);
        }
        let done = rec.finished();
        assert_eq!(done.len(), 1);
        assert_eq!(done[0].status, SpanStatus::Error);
    }
}
