//! Lab 11-02 — OCP strategy registry
//!
//! # Learn the hard way
//!
//! Open for extension: register a new exporter without editing a match
//! soup. Closed for modification of the registry core.

pub trait Exporter {
    fn name(&self) -> &'static str;
    fn export(&self, data: &str) -> String;
}

pub struct JsonExporter;
impl Exporter for JsonExporter {
    fn name(&self) -> &'static str {
        "json"
    }
    fn export(&self, data: &str) -> String {
        format!("\"{data}\"")
    }
}

pub struct PlainExporter;
impl Exporter for PlainExporter {
    fn name(&self) -> &'static str {
        "plain"
    }
    fn export(&self, data: &str) -> String {
        data.to_string()
    }
}

pub struct Registry {
    exporters: Vec<Box<dyn Exporter>>,
}

impl Registry {
    pub fn new() -> Self {
        Registry {
            exporters: Vec::new(),
        }
    }
    pub fn register(&mut self, e: Box<dyn Exporter>) {
        self.exporters.push(e);
    }
    pub fn run(&self, name: &str, data: &str) -> Option<String> {
        self.exporters
            .iter()
            .find(|e| e.name() == name)
            .map(|e| e.export(data))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry() {
        let mut r = Registry::new();
        r.register(Box::new(JsonExporter));
        r.register(Box::new(PlainExporter));
        assert_eq!(r.run("plain", "x").unwrap(), "x");
        assert_eq!(r.run("json", "x").unwrap(), "\"x\"");
        assert!(r.run("pdf", "x").is_none());
    }
}
